// The one short message shown at the bottom of the screen; a new toast replaces the old one.
import { create } from 'zustand';

const TOAST_MS = 4000;

export interface Toast {
  id: number;
  message: string;
  error: boolean;
}

interface ToastState {
  current: Toast | null;
}

export const useToastStore = create<ToastState>(() => ({ current: null }));

let nextId = 1;

/** Shows `message` for a few seconds. */
export function toast(message: string, { error = false } = {}): void {
  const id = nextId++;
  useToastStore.setState({ current: { id, message, error } });
  setTimeout(() => {
    if (useToastStore.getState().current?.id === id) useToastStore.setState({ current: null });
  }, TOAST_MS);
}

/** Toasts the message of a rejected promise; for fire-and-forget actions. */
export function toastError(err: unknown, prefix = ''): void {
  const message = err instanceof Error ? err.message : String(err);
  toast(`${prefix}${message}`, { error: true });
}
