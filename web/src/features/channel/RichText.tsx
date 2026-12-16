// Message text with clickable task keys and "Transcript <id>" links of huddle notes.
import { useNavigate } from 'react-router';
import { Icon } from '../../components/Icon';
import { paths } from '../../lib/routes';
import { openTranscript } from '../../store/ui';

const LINKS = /\b(TEM-\d+|Transcript [0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\b/g;
const TRANSCRIPT_PREFIX = 'Transcript ';

export function RichText({ text }: { text: string }) {
  const navigate = useNavigate();
  // split() with a capture group alternates plain text (even) and matches (odd).
  return text.split(LINKS).map((part, i) => {
    if (i % 2 === 0) return part;
    if (part.startsWith(TRANSCRIPT_PREFIX)) {
      const id = part.slice(TRANSCRIPT_PREFIX.length);
      return (
        <button key={i} className="task-ref" type="button" onClick={() => openTranscript(id)}>
          <Icon name="subtitles" />Open transcript
        </button>
      );
    }
    return (
      <button key={i} className="task-ref mono-sm" type="button" onClick={() => void navigate(paths.task(part))}>{part}</button>
    );
  });
}
