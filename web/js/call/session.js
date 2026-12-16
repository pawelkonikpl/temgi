// One live huddle: local media + signaling socket + peer mesh. Publishes a plain snapshot on every change.
import { LocalMedia } from './media.js';
import { PeerMesh } from './peers.js';
import { joinRoom } from './signaling.js';
import { Transcription } from './transcription.js';

export class CallSession {
  /**
   * @param channel    channel whose huddle to join
   * @param iceServers RTCIceServer[] from the server's /call-config
   * @param onUpdate   (snapshot) => void
   * @param onLost     () => void, called when the server connection drops
   * @param transcriptionConfig `transcription` of /call-config
   */
  constructor({ channel, iceServers, onUpdate, onLost, transcriptionConfig }) {
    Object.assign(this, { channel, iceServers, onUpdate, onLost });
    this.media = new LocalMedia();
    this.transcription = new Transcription({ channel, config: transcriptionConfig, media: this.media });
    this.peers = new Map(); // peer_id -> { peer_id, name, mic, cam, sharing }
    this.room = null;
    this.mesh = null;
    this.me = null;
    this.joinedAt = null;
  }

  /** Rejects with an Error carrying `code` when the server refuses the join. */
  async start(name) {
    await this.media.start();
    try {
      this.room = await joinRoom(this.channel, {
        onMessage: (msg) => this.handle(msg),
        onClose: () => { this.stop(); this.onLost(); },
      });
    } catch (err) {
      this.media.stopAll();
      throw err;
    }
    const { peer_id: selfId, peers } = this.room.welcome;
    this.me = { peer_id: selfId, name: name.trim() };
    this.mesh = new PeerMesh({
      selfId, iceServers: this.iceServers, media: this.media,
      sendSignal: (to, data) => this.room.send({ type: 'signal', to, data }),
      onChange: () => this.emit(),
    });
    for (const p of peers) {
      this.peers.set(p.peer_id, p);
      this.mesh.add(p.peer_id);
    }
    this.joinedAt = Date.now();
    this.publishState();
  }

  handle(msg) {
    switch (msg.type) {
      case 'peer_joined':
        this.peers.set(msg.peer.peer_id, msg.peer);
        this.mesh.add(msg.peer.peer_id);
        break;
      case 'peer_left':
        this.peers.delete(msg.peer_id);
        this.mesh.remove(msg.peer_id);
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
        this.mesh.receive(msg.from, msg.data).catch((err) => console.warn('signal failed', err));
        return;
      case 'error':
        console.warn('huddle error', msg.code, msg.message);
        return;
    }
    this.emit();
  }

  toggleMic() {
    this.media.setMic(!this.media.mic);
    this.transcription.sync();
    this.publishState();
  }

  toggleCam() {
    this.media.setCam(!this.media.cam);
    this.publishState();
  }

  /** Rejects when the user cancels the browser's screen picker. */
  async toggleScreen() {
    if (this.media.sharing) {
      this.stopScreen();
      return;
    }
    const stream = await this.media.startScreen(() => this.stopScreen());
    this.sharedAt = Date.now();
    this.mesh.shareScreen(stream);
    this.publishState();
  }

  stopScreen() {
    if (!this.media.sharing) return;
    this.mesh.unshareScreen();
    this.media.stopScreen();
    this.publishState();
  }

  publishState() {
    this.room.send({ type: 'state', ...this.media.state() });
    this.emit();
  }

  /** Leaves the room and releases camera, microphone and screen. */
  stop() {
    this.transcription.stop();
    this.room?.close();
    this.mesh?.closeAll();
    this.media.stopAll();
  }

  emit() {
    this.onUpdate(this.snapshot());
  }

  snapshot() {
    const m = this.media;
    return {
      status: 'live',
      channel: this.channel,
      joinedAt: this.joinedAt,
      me: {
        ...this.me, ...m.state(), self: true, hasAudio: m.hasAudio, hasVideo: m.hasVideo,
        camera: m.camera, screen: m.screen, sharedAt: this.sharedAt, connected: true,
      },
      transcription: this.transcription.state(),
      peers: [...this.peers.values()].map((p) => ({ ...p, ...this.mesh.streamsOf(p.peer_id) })),
    };
  }
}
