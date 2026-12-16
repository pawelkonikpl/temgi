// One live huddle: local media + signaling socket + peer mesh. Publishes a plain snapshot on every change.
import type { TranscriptionConfig } from '../../api/types';
import { LocalMedia, type MediaState } from './media';
import { PeerMesh } from './peers';
import { joinRoom, type Participant, type Room, type ServerMessage } from './signaling';
import { Transcription, type TranscriptionState } from './transcription';
import type { ChunkHandler } from './recorder';

/** One tile of the huddle view: me or a remote participant. */
export interface CallParticipant extends MediaState {
  peer_id: string;
  name: string;
  self: boolean;
  /** When this participant started sharing; the latest sharer is on stage. */
  sharedAt: number | null;
  camera: MediaStream | null;
  screen: MediaStream | null;
  connected: boolean;
}

export interface LiveCall {
  status: 'live';
  channel: string;
  joinedAt: number;
  me: CallParticipant & { hasAudio: boolean; hasVideo: boolean };
  transcription: TranscriptionState;
  peers: CallParticipant[];
}

interface RemotePeer extends Participant {
  sharedAt: number | null;
}

export interface SessionOptions {
  channel: string;
  iceServers: RTCIceServer[];
  transcriptionConfig: TranscriptionConfig | undefined;
  /** Uploads one recorded chunk of my microphone for transcription. */
  uploadChunk: (channel: string, ...chunk: Parameters<ChunkHandler>) => void;
  onUpdate: (snapshot: LiveCall) => void;
  /** Called when the server connection drops. */
  onLost: () => void;
}

export class CallSession {
  readonly channel: string;
  readonly transcription: Transcription;
  private readonly media = new LocalMedia();
  private readonly peers = new Map<string, RemotePeer>();
  private room: Room | null = null;
  private mesh: PeerMesh | null = null;
  private me: { peer_id: string; name: string } | null = null;
  private joinedAt = 0;
  private sharedAt: number | null = null;

  constructor(private readonly options: SessionOptions) {
    this.channel = options.channel;
    this.transcription = new Transcription(options.transcriptionConfig, this.media,
      (...chunk) => options.uploadChunk(options.channel, ...chunk));
  }

  /** Rejects with a JoinError when the server refuses the join. */
  async start(name: string): Promise<void> {
    await this.media.start();
    try {
      this.room = await joinRoom(this.channel, {
        onMessage: (msg) => this.handle(msg),
        onClose: () => { this.stop(); this.options.onLost(); },
      });
    } catch (err) {
      this.media.stopAll();
      throw err;
    }
    const { peer_id: selfId, peers } = this.room.welcome;
    const room = this.room;
    this.me = { peer_id: selfId, name: name.trim() };
    this.mesh = new PeerMesh({
      selfId, iceServers: this.options.iceServers, media: this.media,
      sendSignal: (to, data) => room.send({ type: 'signal', to, data }),
      onChange: () => this.emit(),
    });
    for (const p of peers) {
      this.peers.set(p.peer_id, { ...p, sharedAt: null });
      this.mesh.add(p.peer_id);
    }
    this.joinedAt = Date.now();
    this.publishState();
  }

  private handle(msg: ServerMessage): void {
    switch (msg.type) {
      case 'peer_joined':
        this.peers.set(msg.peer.peer_id, { ...msg.peer, sharedAt: null });
        this.mesh?.add(msg.peer.peer_id);
        break;
      case 'peer_left':
        this.peers.delete(msg.peer_id);
        this.mesh?.remove(msg.peer_id);
        break;
      case 'state': {
        const peer = this.peers.get(msg.peer_id);
        if (peer) Object.assign(peer, { mic: msg.mic, cam: msg.cam, sharing: msg.sharing, sharedAt: msg.sharing ? Date.now() : null });
        break;
      }
      case 'transcription':
        this.transcription.apply(msg);
        break;
      case 'signal':
        this.mesh?.receive(msg.from, msg.data).catch((err: unknown) => console.warn('signal failed', err));
        return;
      case 'error':
        console.warn('huddle error', msg.code, msg.message);
        return;
      case 'welcome':
        return;
    }
    this.emit();
  }

  toggleMic(): void {
    this.media.setMic(!this.media.mic);
    this.transcription.sync();
    this.publishState();
  }

  toggleCam(): void {
    this.media.setCam(!this.media.cam);
    this.publishState();
  }

  /** Rejects when the user cancels the browser's screen picker. */
  async toggleScreen(): Promise<void> {
    if (this.media.sharing) {
      this.stopScreen();
      return;
    }
    const stream = await this.media.startScreen(() => this.stopScreen());
    this.sharedAt = Date.now();
    this.mesh?.shareScreen(stream);
    this.publishState();
  }

  private stopScreen(): void {
    if (!this.media.sharing) return;
    this.mesh?.unshareScreen();
    this.media.stopScreen();
    this.publishState();
  }

  private publishState(): void {
    this.room?.send({ type: 'state', ...this.media.state() });
    this.emit();
  }

  /** Leaves the room and releases camera, microphone and screen. */
  stop(): void {
    this.transcription.stop();
    this.room?.close();
    this.mesh?.closeAll();
    this.media.stopAll();
  }

  private emit(): void {
    const snapshot = this.snapshot();
    if (snapshot) this.options.onUpdate(snapshot);
  }

  private snapshot(): LiveCall | null {
    const { me, mesh, media: m } = this;
    if (!me || !mesh) return null;
    return {
      status: 'live',
      channel: this.channel,
      joinedAt: this.joinedAt,
      me: {
        ...me, ...m.state(), self: true, hasAudio: m.hasAudio, hasVideo: m.hasVideo,
        camera: m.camera, screen: m.screen, sharedAt: this.sharedAt, connected: true,
      },
      transcription: this.transcription.state(),
      peers: [...this.peers.values()].map((p) => ({ ...p, self: false, ...mesh.streamsOf(p.peer_id) })),
    };
  }
}
