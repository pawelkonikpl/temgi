// Renders the current toast at the end of <body>.
import { createPortal } from 'react-dom';
import { useToastStore } from '../store/toast';

export function Toaster() {
  const current = useToastStore((s) => s.current);
  if (!current) return null;
  return createPortal(
    <div key={current.id} className={`toast${current.error ? ' error' : ''}`} role="status">{current.message}</div>,
    document.body,
  );
}
