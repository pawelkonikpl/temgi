// The local participant's media: microphone and camera (one stream) and an optional screen share.
// Turning the mic or camera off disables the track instead of removing it, so no renegotiation is needed.

export class LocalMedia {
  constructor() {
    this.camera = new MediaStream(); // audio + video tracks, possibly empty
    this.screen = null;              // MediaStream with one video track while sharing
    this.mic = false;
    this.cam = false;
  }

  get hasAudio() { return this.camera.getAudioTracks().length > 0; }
  get hasVideo() { return this.camera.getVideoTracks().length > 0; }
  get sharing() { return this.screen !== null; }

  /** Asks for mic and camera; falls back to whichever is granted, or none (listener). */
  async start() {
    for (const constraints of [{ audio: true, video: true }, { audio: true }, { video: true }]) {
      try {
        this.camera = await navigator.mediaDevices.getUserMedia(constraints);
        break;
      } catch {
        // Denied or no such device: try the next, smaller request.
      }
    }
    this.mic = this.hasAudio;
    this.cam = this.hasVideo;
  }

  setMic(on) {
    this.mic = on && this.hasAudio;
    this.camera.getAudioTracks().forEach((t) => { t.enabled = this.mic; });
  }

  setCam(on) {
    this.cam = on && this.hasVideo;
    this.camera.getVideoTracks().forEach((t) => { t.enabled = this.cam; });
  }

  /** Starts a screen share; `onEnded` runs when the browser's own "Stop sharing" ends it. */
  async startScreen(onEnded) {
    this.screen = await navigator.mediaDevices.getDisplayMedia({ video: true, audio: false });
    this.screen.getVideoTracks()[0].addEventListener('ended', onEnded, { once: true });
    return this.screen;
  }

  stopScreen() {
    this.screen?.getTracks().forEach((t) => t.stop());
    this.screen = null;
  }

  state() {
    return { mic: this.mic, cam: this.cam, sharing: this.sharing };
  }

  stopAll() {
    this.camera.getTracks().forEach((t) => t.stop());
    this.stopScreen();
  }
}
