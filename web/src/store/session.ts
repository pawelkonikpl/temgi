// Whether the session ended while the app was open (any API call answered 401).
import { create } from 'zustand';

interface SessionState {
  expired: boolean;
}

export const useSessionStore = create<SessionState>(() => ({ expired: false }));

export const markSessionExpired = () => useSessionStore.setState({ expired: true });
