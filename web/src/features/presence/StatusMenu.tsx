// Popover under the top-bar avatar: choose Online / In focus / Away and an optional description.
import { useImperativeHandle, useRef, useState, type Ref } from 'react';
import type { ChosenStatus } from '../../lib/presence/my-status';
import { STATUS_LABELS, usePresenceStore } from '../../store/presence';
import { setMyStatus } from './controller';

const CHOICES: ChosenStatus[] = ['online', 'focus', 'away'];
const MAX_TEXT = 80;
const GAP_PX = 8;

export interface StatusMenuHandle {
  /** Shows the menu below `anchor`, filled with my saved status. */
  open: (anchor: HTMLElement) => void;
}

export function StatusMenu({ ref }: { ref: Ref<StatusMenuHandle> }) {
  const menu = useRef<HTMLDivElement>(null);
  const [status, setStatus] = useState<ChosenStatus>('online');
  const [text, setText] = useState('');

  useImperativeHandle(ref, () => ({
    open: (anchor) => {
      const el = menu.current;
      if (!el) return;
      const saved = usePresenceStore.getState().myStatus;
      setStatus(saved.status);
      setText(saved.text);
      el.showPopover();
      const box = anchor.getBoundingClientRect();
      el.style.top = `${box.bottom + GAP_PX}px`;
      el.style.right = `${Math.max(GAP_PX, window.innerWidth - box.right)}px`;
    },
  }));

  return (
    <div ref={menu} className="status-menu" popover="auto" id="status-menu">
      <form
        className="status-form"
        onSubmit={(e) => {
          e.preventDefault();
          setMyStatus(status, text);
          menu.current?.hidePopover();
        }}
      >
        <h2 className="label-sm status-menu-head">Set your status</h2>
        {CHOICES.map((choice) => (
          <label key={choice} className="status-choice label-lg">
            <input type="radio" name="my-status" value={choice} checked={status === choice} onChange={() => setStatus(choice)} />
            <span className="presence-dot" data-status={choice} aria-hidden="true" />
            {STATUS_LABELS[choice]}
          </label>
        ))}
        <input
          className="input" type="text" maxLength={MAX_TEXT} placeholder="What are you working on?"
          aria-label="Status description" value={text} onChange={(e) => setText(e.target.value)}
        />
        <div className="status-actions">
          <button className="btn btn-secondary btn-sm" type="button" onClick={() => setText('')}>Clear</button>
          <button className="btn btn-primary btn-sm" type="submit">Save</button>
        </div>
      </form>
    </div>
  );
}
