// Records the user's own microphone in short, self-contained chunks while transcription is on.
// Every chunk is a fresh MediaRecorder, so each upload is a complete WebM file the server can
// transcribe on its own. A muted microphone records nothing.

const MIME = 'audio/webm;codecs=opus';
const MAX_CHUNK_MS = 20_000;

export class ChunkRecorder {
  /**
   * @param track    the microphone MediaStreamTrack
   * @param chunkMs  chunk length from /call-config
   * @param onChunk  (blob, startedAt, durationMs) => void
   */
  constructor({ track, chunkMs, onChunk }) {
    Object.assign(this, { track, onChunk });
    this.chunkMs = Math.min(chunkMs, MAX_CHUNK_MS);
    this.recorder = null;
    this.timer = null;
    this.running = false;
  }

  static supported() {
    return typeof MediaRecorder !== 'undefined' && MediaRecorder.isTypeSupported(MIME);
  }

  start() {
    if (this.running) return;
    this.running = true;
    this.next();
  }

  /** Stops and uploads what was recorded so far. */
  stop() {
    this.running = false;
    clearTimeout(this.timer);
    if (this.recorder?.state === 'recording') this.recorder.stop();
    this.recorder = null;
  }

  next() {
    if (!this.running || this.track.readyState !== 'live') return;
    const recorder = new MediaRecorder(new MediaStream([this.track]), { mimeType: MIME });
    const parts = [];
    const startedAt = Date.now();
    recorder.ondataavailable = (e) => { if (e.data.size) parts.push(e.data); };
    recorder.onstop = () => {
      const durationMs = Math.min(Date.now() - startedAt, MAX_CHUNK_MS);
      if (parts.length) this.onChunk(new Blob(parts, { type: MIME }), startedAt, durationMs);
      this.next();
    };
    recorder.start();
    this.recorder = recorder;
    this.timer = setTimeout(() => { if (recorder.state === 'recording') recorder.stop(); }, this.chunkMs);
  }
}
