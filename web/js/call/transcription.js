// Transcription inside a live huddle: follows the server's on/off announcements and records the
// user's own microphone in chunks while it is on and the mic is not muted.
import { api } from '../api.js';
import { ChunkRecorder } from './recorder.js';

export class Transcription {
  /**
   * @param channel  huddle channel
   * @param config   `transcription` of /call-config: { enabled, chunk_seconds }
   * @param media    LocalMedia of the session
   */
  constructor({ channel, config, media }) {
    Object.assign(this, { channel, media });
    this.enabled = !!config?.enabled;
    this.chunkMs = (config?.chunk_seconds ?? 15) * 1000;
    this.on = false;
    this.by = null;
    this.id = null;
    this.recorder = null;
  }

  /** Applies a `transcription` message from the server. */
  apply({ on, by, transcript_id: id }) {
    Object.assign(this, { on, by, id });
    this.sync();
  }

  /** Records only while transcription is on and the microphone is live. */
  sync() {
    const track = this.media.camera.getAudioTracks()[0];
    const shouldRecord = this.on && this.media.mic && track && ChunkRecorder.supported();
    if (shouldRecord && !this.recorder) {
      this.recorder = new ChunkRecorder({
        track, chunkMs: this.chunkMs,
        onChunk: (blob, startedAt, durationMs) => this.upload(blob, startedAt, durationMs),
      });
      this.recorder.start();
    } else if (!shouldRecord && this.recorder) {
      this.recorder.stop();
      this.recorder = null;
    }
  }

  upload(blob, startedAt, durationMs) {
    api.uploadChunk(this.channel, blob, startedAt, durationMs)
      .catch((err) => console.warn('transcript chunk rejected', err.message));
  }

  /** Flushes the last chunk; the server still accepts it while the transcript is processing. */
  stop() {
    this.on = false;
    this.sync();
  }

  state() {
    return { enabled: this.enabled, on: this.on, by: this.by, id: this.id };
  }
}
