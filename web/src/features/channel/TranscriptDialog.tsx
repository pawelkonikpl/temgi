// Read-only view of one huddle transcript: status, summary notes and every segment.
// Opened from chat messages and the task view; closes when the address changes.
import { useQueryClient } from '@tanstack/react-query';
import { useEffect, useState } from 'react';
import { useLocation } from 'react-router';
import { api } from '../../api/endpoints';
import { keys } from '../../api/keys';
import { useTranscript } from '../../api/queries';
import type { Segment, Transcript, TranscriptStatus } from '../../api/types';
import { Icon } from '../../components/Icon';
import { Modal } from '../../components/Modal';
import { toastError } from '../../store/toast';
import { closeTranscript, useUiStore } from '../../store/ui';

const STATUS: Record<TranscriptStatus, string> = {
  recording: 'Recording…',
  processing: 'Writing notes…',
  done: 'Done',
  summary_failed: 'Notes could not be written',
};

/** Renders the dialog of the transcript chosen anywhere in the app. */
export function TranscriptDialogHost() {
  const id = useUiStore((s) => s.transcriptId);
  const { pathname } = useLocation();
  useEffect(() => closeTranscript, [pathname]);
  return id ? <TranscriptDialog key={id} id={id} /> : null;
}

function TranscriptDialog({ id }: { id: string }) {
  const transcript = useTranscript(id);
  useEffect(() => {
    if (transcript.error) {
      toastError(transcript.error, 'Transcript: ');
      closeTranscript();
    }
  }, [transcript.error]);
  if (!transcript.data) return null;
  return (
    <Modal className="transcript-dialog" label="Huddle transcript" onClose={closeTranscript}>
      {(close) => <TranscriptBody transcript={transcript.data} close={close} />}
    </Modal>
  );
}

function TranscriptBody({ transcript: t, close }: { transcript: Transcript; close: () => void }) {
  const queryClient = useQueryClient();
  const [retrying, setRetrying] = useState(false);
  const retry = async () => {
    setRetrying(true);
    try {
      queryClient.setQueryData(keys.transcript(t.id), await api.retrySummary(t.id));
    } catch (err) {
      toastError(err, 'Notes: ');
    } finally {
      setRetrying(false);
    }
  };
  return (
    <div className="dialog-form">
      <div className="transcript-head">
        <h2 className="headline-md">#{t.channel} huddle</h2>
        <span className={`pill pill-outline transcript-status-${t.status}`}>{STATUS[t.status]}</span>
      </div>
      <p className="body-sm text-muted">{`Started by ${t.started_by} · ${new Date(t.started_at).toLocaleString()}`}</p>
      {t.summary && (
        <section className="transcript-summary">
          <h3 className="label-lg">Notes</h3>
          <p className="body-md transcript-pre">{t.summary}</p>
        </section>
      )}
      {t.status === 'summary_failed' && (
        <button className="btn btn-secondary" type="button" disabled={retrying} onClick={() => void retry()}>
          <Icon name="refresh" />Retry summary
        </button>
      )}
      <section className="transcript-segments">
        <h3 className="label-lg">Transcript</h3>
        {t.segments.length === 0
          ? <p className="body-sm text-muted">Nothing was said, or nothing could be recognized.</p>
          : t.segments.map((s, i) => <SegmentLine key={i} segment={s} />)}
      </section>
      <div className="dialog-actions">
        <button className="btn btn-secondary" type="button" onClick={close}>Close</button>
      </div>
    </div>
  );
}

function SegmentLine({ segment: s }: { segment: Segment }) {
  return (
    <p className="body-sm transcript-line">
      <time className="mono-sm text-muted" dateTime={s.started_at}>
        {new Date(s.started_at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
      </time>
      <span className="label-lg">{s.author}</span> {s.text}
    </p>
  );
}
