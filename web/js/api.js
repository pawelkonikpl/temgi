// The only module that talks HTTP. Every function resolves with parsed JSON or rejects with ApiError.
// The session cookie rides along; state-changing requests add `X-CSRF: 1`, which the server
// requires so another site can't act with the user's cookie. A 401 means the session ended.

const SAFE_METHODS = ['GET', 'HEAD'];
let onUnauthenticated = () => {};

/** Called once with a 401 from any request but `/auth/me` (e.g. to show the sign-in screen). */
export function setUnauthenticatedHandler(fn) {
  onUnauthenticated = fn;
}

export class ApiError extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}

async function request(method, path, body) {
  const init = { method, headers: {} };
  if (!SAFE_METHODS.includes(method)) init.headers['x-csrf'] = '1';
  if (body !== undefined) {
    init.headers['content-type'] = 'application/json';
    init.body = JSON.stringify(body);
  }
  const res = await fetch(path, init);
  const data = await res.json().catch(() => null);
  if (res.status === 401 && path !== '/auth/me') onUnauthenticated();
  if (!res.ok) throw new ApiError(res.status, data?.error ?? `HTTP ${res.status}`);
  return data;
}

const enc = encodeURIComponent;

export const api = {
  me: () => request('GET', '/auth/me'),
  logout: () => request('POST', '/auth/logout'),

  listBoards: () => request('GET', '/boards'),
  getBoard: (slug) => request('GET', `/boards/${enc(slug)}`),
  createBoard: (board) => request('POST', '/boards', board),
  updateBoard: (slug, patch) => request('PATCH', `/boards/${enc(slug)}`, patch),
  replaceColumns: (slug, columns) => request('PUT', `/boards/${enc(slug)}/columns`, columns),

  /** Tasks of a board; only those of `sprint` (an id) when given. */
  listTasks: (board, sprint) => request('GET', `/tasks?board=${enc(board)}${sprint ? `&sprint=${enc(sprint)}` : ''}`),
  getTask: (key) => request('GET', `/tasks/${enc(key)}`),
  createTask: (task) => request('POST', '/tasks', task),
  updateTask: (key, patch) => request('PATCH', `/tasks/${enc(key)}`, patch),
  /** Task with pinned threads, acceptance criteria and comments. */
  getTaskContext: (key) => request('GET', `/tasks/${enc(key)}/context`),
  addCriterion: (key, text) => request('POST', `/tasks/${enc(key)}/criteria`, { text }),
  updateCriterion: (key, id, patch) => request('PATCH', `/tasks/${enc(key)}/criteria/${enc(id)}`, patch),
  deleteCriterion: (key, id) => request('DELETE', `/tasks/${enc(key)}/criteria/${enc(id)}`),
  addComment: (key, comment) => request('POST', `/tasks/${enc(key)}/comments`, comment),

  listAllSprints: () => request('GET', '/sprints'),
  listSprints: (board) => request('GET', `/boards/${enc(board)}/sprints`),
  createSprint: (board, sprint) => request('POST', `/boards/${enc(board)}/sprints`, sprint),
  updateSprint: (id, patch) => request('PATCH', `/sprints/${enc(id)}`, patch),

  listChannels: () => request('GET', '/channels'),
  createChannel: (name) => request('POST', '/channels', { name }),
  listMessages: (channel) => request('GET', `/channels/${enc(channel)}/messages`),
  postMessage: (channel, msg) => request('POST', `/channels/${enc(channel)}/messages`, msg),

  callConfig: () => request('GET', '/call-config'),
  /** Switches transcription of the channel's huddle; only participants may. */
  setTranscription: (channel, on) => request('POST', `/channels/${enc(channel)}/call/transcript`, { on }),
  listTranscripts: (channel) => request('GET', `/channels/${enc(channel)}/transcripts`),
  getTranscript: (id) => request('GET', `/transcripts/${enc(id)}`),
  retrySummary: (id) => request('POST', `/transcripts/${enc(id)}/summary`, {}),
  pinTranscript: (key, transcriptId) => request('POST', `/tasks/${enc(key)}/transcripts`, { transcript_id: transcriptId }),
  /** One recorded chunk of the user's own microphone; resolves with the segment or null (silence). */
  uploadChunk: async (channel, blob, startedAt, durationMs) => {
    const form = new FormData();
    form.append('audio', blob, 'chunk.webm');
    form.append('started_at', new Date(startedAt).toISOString());
    form.append('duration_ms', String(Math.max(1, Math.round(durationMs))));
    const res = await fetch(`/channels/${enc(channel)}/call/transcript/chunks`, {
      method: 'POST', headers: { 'x-csrf': '1' }, body: form,
    });
    if (res.status === 204) return null;
    const data = await res.json().catch(() => null);
    if (!res.ok) throw new ApiError(res.status, data?.error ?? `HTTP ${res.status}`);
    return data;
  },
  activeCalls: () => request('GET', '/calls'),
};
