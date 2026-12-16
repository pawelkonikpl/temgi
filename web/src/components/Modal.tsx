// Native modal <dialog>, opened on mount. Closing it (Esc, Cancel, done) calls `onClose`,
// and the parent stops rendering it.
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { createPortal } from 'react-dom';

interface ModalProps {
  onClose: () => void;
  className?: string;
  label?: string;
  children: (close: () => void) => ReactNode;
}

export function Modal({ onClose, className, label, children }: ModalProps) {
  const [dialog, setDialog] = useState<HTMLDialogElement | null>(null);
  const onCloseRef = useRef(onClose);

  useEffect(() => {
    onCloseRef.current = onClose;
  }, [onClose]);

  useEffect(() => {
    if (!dialog) return undefined;
    // A close queued by a StrictMode remount may arrive after the dialog was reopened: ignore it.
    const handleClose = () => { if (!dialog.open) onCloseRef.current(); };
    dialog.addEventListener('close', handleClose);
    if (!dialog.open) dialog.showModal();
    return () => {
      dialog.removeEventListener('close', handleClose);
      if (dialog.open) dialog.close();
    };
  }, [dialog]);

  const close = () => dialog?.close();
  return createPortal(
    <dialog ref={setDialog} className={className} aria-label={label}>{children(close)}</dialog>,
    document.body,
  );
}
