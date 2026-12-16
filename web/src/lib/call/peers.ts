// WebRTC mesh: one RTCPeerConnection per remote participant, negotiated with the
// "perfect negotiation" pattern (MDN) so either side may renegotiate at any time.
// A peer announces its screen-share stream id over signaling before adding the track,
// which lets the receiver tell the screen apart from the camera.
import type { LocalMedia } from './media';
import type { SignalData } from './signaling';

export interface RemoteStreams {
  camera: MediaStream | null;
  screen: MediaStream | null;
  connected: boolean;
}

interface LinkOptions {
  polite: boolean;
  iceServers: RTCIceServer[];
  send: (data: SignalData) => void;
  onChange: () => void;
}

class PeerLink {
  readonly pc: RTCPeerConnection;
  camera: MediaStream | null = null;
  screen: MediaStream | null = null;
  private makingOffer = false;
  private ignoreOffer = false;
  private screenStreamId: string | null = null;
  private screenSenders: RTCRtpSender[] = [];
  private readonly polite: boolean;
  private readonly send: (data: SignalData) => void;
  private readonly onChange: () => void;

  constructor({ polite, iceServers, send, onChange }: LinkOptions) {
    this.polite = polite;
    this.send = send;
    this.onChange = onChange;
    this.pc = new RTCPeerConnection({ iceServers });
    this.pc.onnegotiationneeded = () => void this.offer();
    this.pc.onicecandidate = ({ candidate }) => { if (candidate) send({ candidate }); };
    this.pc.ontrack = ({ track, streams }) => this.track(track, streams[0]);
    this.pc.onconnectionstatechange = () => onChange();
  }

  private async offer(): Promise<void> {
    try {
      this.makingOffer = true;
      await this.pc.setLocalDescription();
      this.send({ description: this.pc.localDescription });
    } catch (err) {
      console.warn('offer failed', err);
    } finally {
      this.makingOffer = false;
    }
  }

  private track(track: MediaStreamTrack, stream: MediaStream | undefined): void {
    if (!stream) return;
    if (stream.id === this.screenStreamId) this.screen = stream;
    else this.camera = stream;
    track.addEventListener('unmute', this.onChange);
    stream.onremovetrack = () => {
      if (stream === this.screen && stream.getTracks().length === 0) this.screen = null;
      this.onChange();
    };
    this.onChange();
  }

  async receive(data: SignalData): Promise<void> {
    if ('screen' in data) {
      this.screenStreamId = data.screen;
      if (data.screen === null) this.screen = null;
      this.onChange();
    } else if ('description' in data) {
      if (data.description) await this.receiveDescription(data.description);
    } else {
      try {
        await this.pc.addIceCandidate(data.candidate);
      } catch (err) {
        if (!this.ignoreOffer) throw err;
      }
    }
  }

  private async receiveDescription(description: RTCSessionDescriptionInit): Promise<void> {
    const collision = description.type === 'offer'
      && (this.makingOffer || this.pc.signalingState !== 'stable');
    this.ignoreOffer = !this.polite && collision;
    if (this.ignoreOffer) return;
    await this.pc.setRemoteDescription(description);
    if (description.type === 'offer') {
      await this.pc.setLocalDescription();
      this.send({ description: this.pc.localDescription });
    }
  }

  addStream(stream: MediaStream): RTCRtpSender[] {
    return stream.getTracks().map((t) => this.pc.addTrack(t, stream));
  }

  shareScreen(stream: MediaStream): void {
    this.send({ screen: stream.id });
    this.screenSenders = this.addStream(stream);
  }

  unshareScreen(): void {
    this.screenSenders.forEach((s) => { this.pc.removeTrack(s); });
    this.screenSenders = [];
    this.send({ screen: null });
  }

  get connected(): boolean {
    return this.pc.connectionState === 'connected';
  }
}

interface MeshOptions {
  /** This participant's peer id; decides who is "polite" in a collision. */
  selfId: string;
  iceServers: RTCIceServer[];
  /** Whose tracks every link sends. */
  media: LocalMedia;
  sendSignal: (peerId: string, data: SignalData) => void;
  /** Called when remote streams or connection states change. */
  onChange: () => void;
}

export class PeerMesh {
  private readonly links = new Map<string, PeerLink>();

  constructor(private readonly options: MeshOptions) {}

  add(peerId: string): PeerLink {
    const existing = this.links.get(peerId);
    if (existing) return existing;
    const { selfId, iceServers, media, sendSignal, onChange } = this.options;
    const link = new PeerLink({
      polite: selfId > peerId,
      iceServers,
      send: (data) => sendSignal(peerId, data),
      onChange: () => onChange(),
    });
    this.links.set(peerId, link);
    link.addStream(media.camera);
    if (media.screen) link.shareScreen(media.screen);
    return link;
  }

  remove(peerId: string): void {
    this.links.get(peerId)?.pc.close();
    this.links.delete(peerId);
  }

  /** Signals may arrive before `peer_joined` is processed, so an unknown sender gets a link. */
  async receive(from: string, data: SignalData): Promise<void> {
    await this.add(from).receive(data);
  }

  shareScreen(stream: MediaStream): void {
    this.links.forEach((l) => { l.shareScreen(stream); });
  }

  unshareScreen(): void {
    this.links.forEach((l) => { l.unshareScreen(); });
  }

  streamsOf(peerId: string): RemoteStreams {
    const link = this.links.get(peerId);
    return link
      ? { camera: link.camera, screen: link.screen, connected: link.connected }
      : { camera: null, screen: null, connected: false };
  }

  closeAll(): void {
    this.links.forEach((l) => { l.pc.close(); });
    this.links.clear();
  }
}
