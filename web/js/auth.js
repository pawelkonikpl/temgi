// Who is signed in. Login and logout are server routes (/auth/*); the browser never sees a token.
import { api, ApiError } from './api.js';
import { set } from './store.js';

/** Loads the signed-in user into the store; resolves false when nobody is signed in. */
export async function loadMe() {
  try {
    const me = await api.me();
    set({ me, user: me.name });
    return true;
  } catch (err) {
    if (err instanceof ApiError && err.status === 401) return false;
    throw err;
  }
}

/** Starts the Keycloak login and comes back to the current view. */
export function login() {
  const back = location.pathname + location.hash;
  location.assign(`/auth/login?return_to=${encodeURIComponent(back)}`);
}

/** Ends the session here and in Keycloak, which then sends the browser back to `/`. */
export async function logout() {
  const { logout_url: next } = await api.logout();
  location.assign(next || '/');
}
