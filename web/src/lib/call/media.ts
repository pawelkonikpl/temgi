// The local participant's media: microphone and camera (one stream) and an optional screen share.
// Turning the mic or camera off disables the track instead of removing it, so no renegotiation is needed.

export interface MediaState {
  mic: boolean;
  cam: boolean;
  sharing: boolean;
}

export class LocalMedia {
  /** Audio + video tracks, possibly empty. */
  camera = new MediaStream();
  /** One video track while sharing. */
  screen: MediaStream | null = null;
  mic = false;
  cam = false;

  get hasAudio(): boolean { return this.camera.getAudioTracks().length > 0; }
  get hasVideo(): boolean { return this.camera.getVideoTracks().length > 0; }
  get sharing(): boolean { return this.screen !== null; }

  /** Asks for mic and camera; falls back to whichever is granted, or none (listener). */
  async start(): Promise<void> {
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

  setMic(on: boolean): void {
    this.mic = on && this.hasAudio;
    this.camera.getAudioTracks().forEach((t) => { t.enabled = this.mic; });
  }

  setCam(on: boolean): void {
    this.cam = on && this.hasVideo;
    this.camera.getVideoTracks().forEach((t) => { t.enabled = this.cam; });
  }

  /** Starts a screen share; `onEnded` runs when the browser's own "Stop sharing" ends it. */
  async startScreen(onEnded: () => void): Promise<MediaStream> {
    const screen = await navigator.mediaDevices.getDisplayMedia({ video: true, audio: false });
    screen.getVideoTracks()[0]?.addEventListener('ended', onEnded, { once: true });
    this.screen = screen;
    return screen;
  }

  stopScreen(): void {
    this.screen?.getTracks().forEach((t) => { t.stop(); });
    this.screen = null;
  }

  state(): MediaState {
    return { mic: this.mic, cam: this.cam, sharing: this.sharing };
  }

  stopAll(): void {
    this.camera.getTracks().forEach((t) => { t.stop(); });
    this.stopScreen();
  }
}
