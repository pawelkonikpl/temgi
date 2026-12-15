// WebRTC mesh: one RTCPeerConnection per remote participant, negotiated with the
// "perfect negotiation" pattern (MDN) so either side may renegotiate at any time.
// A peer announces its screen-share stream id over signaling before adding the track,
// which lets the receiver tell the screen apart from the camera.

class PeerLink {
  constructor({ polite, iceServers, send, onChange }) {
    this.polite = polite;
    this.send = send;
    this.onChange = onChange;
    this.makingOffer = false;
    this.ignoreOffer = false;
    this.camera = null;         // remote MediaStream with mic + camera
    this.screen = null;         // remote MediaStream with the shared screen
    this.screenStreamId = null; // announced by the remote peer
    this.screenSenders = [];
    this.pc = new RTCPeerConnection({ iceServers });
    this.pc.onnegotiationneeded = () => this.offer();
    this.pc.onicecandidate = ({ candidate }) => { if (candidate) send({ candidate }); };
    this.pc.ontrack = ({ track, streams }) => this.track(track, streams[0]);
    this.pc.onconnectionstatechange = () => onChange();
  }

  async offer() {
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

  track(track, stream) {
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

  async receive(data) {
    if ('screen' in data) {
      this.screenStreamId = data.screen;
      if (data.screen === null) this.screen = null;
      this.onChange();
    } else if (data.description) {
      await this.receiveDescription(data.description);
    } else if (data.candidate) {
      try {
        await this.pc.addIceCandidate(data.candidate);
      } catch (err) {
        if (!this.ignoreOffer) throw err;
      }
    }
  }

  async receiveDescription(description) {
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

  addStream(stream) {
    return stream.getTracks().map((t) => this.pc.addTrack(t, stream));
  }

  shareScreen(stream) {
    this.send({ screen: stream.id });
    this.screenSenders = this.addStream(stream);
  }

  unshareScreen() {
    this.screenSenders.forEach((s) => this.pc.removeTrack(s));
    this.screenSenders = [];
    this.send({ screen: null });
  }

  get connected() {
    return this.pc.connectionState === 'connected';
  }
}

export class PeerMesh {
  /**
   * @param selfId     this participant's peer id; decides who is "polite" in a collision
   * @param media      LocalMedia whose tracks every link sends
   * @param sendSignal (peerId, data) => void
   * @param onChange   () => void, called when remote streams or connection states change
   */
  constructor({ selfId, iceServers, media, sendSignal, onChange }) {
    Object.assign(this, { selfId, iceServers, media, sendSignal, onChange });
    this.links = new Map();
  }

  add(peerId) {
    if (this.links.has(peerId)) return;
    const link = new PeerLink({
      polite: this.selfId > peerId,
      iceServers: this.iceServers,
      send: (data) => this.sendSignal(peerId, data),
      onChange: () => this.onChange(),
    });
    this.links.set(peerId, link);
    link.addStream(this.media.camera);
    if (this.media.screen) link.shareScreen(this.media.screen);
  }

  remove(peerId) {
    this.links.get(peerId)?.pc.close();
    this.links.delete(peerId);
  }

  /** Signals may arrive before `peer_joined` is processed, so an unknown sender gets a link. */
  async receive(from, data) {
    this.add(from);
    await this.links.get(from).receive(data);
  }

  shareScreen(stream) {
    this.links.forEach((l) => l.shareScreen(stream));
  }

  unshareScreen() {
    this.links.forEach((l) => l.unshareScreen());
  }

  /** { camera, screen, connected } of one remote participant. */
  streamsOf(peerId) {
    const link = this.links.get(peerId);
    return link
      ? { camera: link.camera, screen: link.screen, connected: link.connected }
      : { camera: null, screen: null, connected: false };
  }

  closeAll() {
    this.links.forEach((l) => l.pc.close());
    this.links.clear();
  }
}
