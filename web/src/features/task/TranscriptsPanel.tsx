// "Huddle transcripts" panel of the task view: transcripts pinned to the task, and a picker
// that pins a finished transcript of the board's linked channel.
import { useState } from 'react';
import { api } from '../../api/endpoints';
import type { Transcript } from '../../api/types';
import { Icon } from '../../components/Icon';
import { toast, toastError } from '../../store/toast';
import { openTranscript } from '../../store/ui';
import { pinTranscript } from './actions';

const FINISHED = new Set(['done', 'summary_failed']);

interface TranscriptsPanelProps {
  taskKey: string;
  pinned: Transcript[];
  /** The board's linked channel; without one nothing can be pinned. */
  channel: string | null;
}

export function TranscriptsPanel({ taskKey, pinned, channel }: TranscriptsPanelProps) {
  const [options, setOptions] = useState<Transcript[] | null>(null);
  const [pinning, setPinning] = useState(false);

  const showPicker = async (from: string) => {
    const taken = new Set(pinned.map((t) => t.id));
    let finished: Transcript[];
    try {
      finished = (await api.listTranscripts(from)).filter((t) => FINISHED.has(t.status) && !taken.has(t.id));
    } catch (err) {
      toastError(err, 'Transcripts: ');
      return;
    }
    if (finished.length === 0) toast(`No finished #${from} transcript left to pin`);
    else setOptions(finished);
  };
  const pin = async (id: string) => {
    if (!id) return;
    setPinning(true);
    try {
      await pinTranscript(taskKey, id);
      setOptions(null);
    } catch (err) {
      toastError(err, 'Pin failed: ');
    } finally {
      setPinning(false);
    }
  };

  return (
    <section className="panel" aria-label="Huddle transcripts">
      <div className="panel-head">
        <h2 className="headline-sm">Huddle transcripts</h2>
        {channel && !options && (
          <button className="link-btn" type="button" onClick={() => void showPicker(channel)}><Icon name="push_pin" />Pin transcript</button>
        )}
        {options && (
          <select className="input" aria-label="Transcript to pin" autoFocus disabled={pinning} defaultValue="" onChange={(e) => void pin(e.target.value)}>
            <option value="">Choose a transcript…</option>
            {options.map((t) => <option key={t.id} value={t.id}>{`${new Date(t.started_at).toLocaleString()} · ${t.started_by}`}</option>)}
          </select>
        )}
      </div>
      {pinned.length === 0
        ? <p className="body-sm text-muted">No huddle transcript is pinned to this ticket yet.</p>
        : <div className="linked-grid">{pinned.map((t) => <PinnedItem key={t.id} transcript={t} />)}</div>}
    </section>
  );
}

function PinnedItem({ transcript: t }: { transcript: Transcript }) {
  return (
    <button className="linked-item" type="button" onClick={() => openTranscript(t.id)}>
      <div className="linked-item-main">
        <Icon name="subtitles" className="text-secondary" />
        <div>
          <p className="label-lg truncate">{`#${t.channel} · ${new Date(t.started_at).toLocaleString()}`}</p>
          <p className="label-md text-muted truncate">{firstLine(t.summary) ?? `${t.segments.length} segments`}</p>
        </div>
      </div>
      <span className="label-md text-secondary">Open</span>
    </button>
  );
}

function firstLine(summary: string | null): string | null {
  const lines = summary?.split('\n').filter((l) => !l.trim().startsWith('#')) ?? [];
  return lines.map((l) => l.replace(/^[*\-\s]+/, '').trim()).find(Boolean) ?? null;
}
