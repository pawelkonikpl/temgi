// The only HTTP client. Every call resolves with parsed JSON or rejects with ApiError.
// The session cookie rides along; state-changing requests add `X-CSRF: 1`, which the server
// requires so another site can't act with the user's cookie. A 401 means the session ended.

const SAFE_METHODS = ['GET', 'HEAD'];
const ME_PATH = '/auth/me';

let onUnauthenticated: () => void = () => {};

/** Called with a 401 from any request but `/auth/me` (e.g. to show the sign-in screen). */
export function setUnauthenticatedHandler(fn: () => void): void {
  onUnauthenticated = fn;
}

export class ApiError extends Error {
  readonly status: number;

  constructor(status: number, message: string) {
    super(message);
    this.status = status;
  }
}

export function isApiError(err: unknown, status?: number): err is ApiError {
  return err instanceof ApiError && (status === undefined || err.status === status);
}

async function errorFrom(res: Response): Promise<ApiError> {
  const data = (await res.json().catch(() => null)) as { error?: string } | null;
  return new ApiError(res.status, data?.error ?? `HTTP ${res.status}`);
}

/** Sends `init` to `path`; checks the status and reports a 401. */
export async function send(path: string, init: RequestInit = {}): Promise<Response> {
  const method = init.method ?? 'GET';
  const headers = new Headers(init.headers);
  if (!SAFE_METHODS.includes(method)) headers.set('x-csrf', '1');
  const res = await fetch(path, { ...init, method, headers });
  if (res.status === 401 && path !== ME_PATH) onUnauthenticated();
  if (!res.ok) throw await errorFrom(res);
  return res;
}

/** JSON request; `body` is serialized when given. An empty reply (204) resolves with null. */
export async function request<T>(method: string, path: string, body?: unknown): Promise<T> {
  const init: RequestInit = { method };
  if (body !== undefined) {
    init.headers = { 'content-type': 'application/json' };
    init.body = JSON.stringify(body);
  }
  const res = await send(path, init);
  const text = await res.text();
  return (text ? JSON.parse(text) : null) as T;
}
