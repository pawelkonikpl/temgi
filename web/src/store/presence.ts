// Who is online (from the presence socket) and the status I chose in the status menu.
import { create } from 'zustand';
import type { PresenceStatus, PresenceUser } from '../api/types';
import { loadMyStatus, type MyStatus } from '../lib/presence/my-status';

interface PresenceState {
  /** Everyone online, in the order of `GET /presence`. */
  users: PresenceUser[];
  myStatus: MyStatus;
}

export const usePresenceStore = create<PresenceState>(() => ({ users: [], myStatus: loadMyStatus() }));

export const STATUS_LABELS: Record<PresenceStatus, string> = {
  online: 'Online', huddle: 'In huddle', focus: 'In focus', away: 'Away',
};

const RANK: Record<PresenceStatus, number> = { online: 0, huddle: 0, focus: 1, away: 2 };

/** Online and huddle, then focus, then away; by name inside. */
export function sortPresence(users: PresenceUser[]): PresenceUser[] {
  return [...users].sort((a, b) => RANK[a.status] - RANK[b.status] || (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
}

/** The online user with this name, or undefined while they are offline. */
export function usePresenceOf(name: string): PresenceUser | undefined {
  return usePresenceStore((s) => s.users.find((u) => u.name === name));
}
