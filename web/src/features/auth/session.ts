// Who is signed in. Login and logout are server routes (/auth/*); the browser never sees a token.
import { useQuery } from '@tanstack/react-query';
import { isApiError } from '../../api/client';
import { api } from '../../api/endpoints';
import { keys } from '../../api/keys';
import type { CurrentUser } from '../../api/types';

/** The signed-in user; resolves with null when nobody is signed in. */
async function loadMe(): Promise<CurrentUser | null> {
  try {
    return await api.me();
  } catch (err) {
    if (isApiError(err, 401)) return null;
    throw err;
  }
}

export const useMe = () => useQuery({ queryKey: keys.me, queryFn: loadMe, staleTime: Infinity });

/** Display name of the signed-in user ('' while unknown): authors, assignees and huddles use it. */
export function useUserName(): string {
  return useMe().data?.name ?? '';
}

/** Whether the signed-in user has the Keycloak admin role (creates boards, renames, links channels). */
export function useIsAdmin(): boolean {
  return useMe().data?.is_admin ?? false;
}

/** Starts the Keycloak login and comes back to the current view. */
export function login(): void {
  const back = location.pathname + location.hash;
  location.assign(`/auth/login?return_to=${encodeURIComponent(back)}`);
}

/** Ends the session here and in Keycloak, which then sends the browser back to `/`. */
export async function logout(): Promise<void> {
  const { logout_url: next } = await api.logout();
  location.assign(next || '/');
}
