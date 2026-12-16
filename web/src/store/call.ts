// The huddle this tab is in, or is joining: a snapshot of the CallSession, never the session itself.
import { create } from 'zustand';
import type { LiveCall } from '../lib/call/session';

export type CallState =
  | LiveCall
  | { status: 'joining' | 'needs-name'; channel: string }
  | { status: 'error'; channel: string; error: string };

interface CallStore {
  call: CallState | null;
}

export const useCallStore = create<CallStore>(() => ({ call: null }));

export const setCall = (call: CallState | null) => useCallStore.setState({ call });
