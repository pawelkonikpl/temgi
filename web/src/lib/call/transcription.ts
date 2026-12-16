// Transcription inside a live huddle: follows the server's on/off announcements and records the
// user's own microphone in chunks while it is on and the mic is not muted.
import type { TranscriptionConfig } from '../../api/types';
import type { LocalMedia } from './media';
import { ChunkRecorder, type ChunkHandler } from './recorder';

export interface TranscriptionState {
  enabled: boolean;
  on: boolean;
  by: string | null;
  id: string | null;
}

const DEFAULT_CHUNK_SECONDS = 15;

export class Transcription {
  private readonly enabled: boolean;
  private readonly chunkMs: number;
  on = false;
  private by: string | null = null;
  private id: string | null = null;
  private recorder: ChunkRecorder | null = null;

  /** `upload` sends one recorded chunk of this user's microphone to the server. */
  constructor(config: TranscriptionConfig | undefined, private readonly media: LocalMedia, private readonly upload: ChunkHandler) {
    this.enabled = !!config?.enabled;
    this.chunkMs = (config?.chunk_seconds ?? DEFAULT_CHUNK_SECONDS) * 1000;
  }

  /** Applies a `transcription` message from the server. */
  apply({ on, by, transcript_id }: { on: boolean; by: string | null; transcript_id: string | null }): void {
    this.on = on;
    this.by = by;
    this.id = transcript_id;
    this.sync();
  }

  /** Records only while transcription is on and the microphone is live. */
  sync(): void {
    const track = this.media.camera.getAudioTracks()[0];
    const shouldRecord = this.on && this.media.mic && track && ChunkRecorder.supported();
    if (shouldRecord && !this.recorder) {
      this.recorder = new ChunkRecorder(track, this.chunkMs, this.upload);
      this.recorder.start();
    } else if (!shouldRecord && this.recorder) {
      this.recorder.stop();
      this.recorder = null;
    }
  }

  /** Flushes the last chunk; the server still accepts it while the transcript is processing. */
  stop(): void {
    this.on = false;
    this.sync();
  }

  state(): TranscriptionState {
    return { enabled: this.enabled, on: this.on, by: this.by, id: this.id };
  }
}
