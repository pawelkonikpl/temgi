// The only module that talks HTTP. Every function resolves with parsed JSON or rejects with ApiError.

export class ApiError extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}

async function request(method, path, body) {
  const init = { method, headers: {} };
  if (body !== undefined) {
    init.headers['content-type'] = 'application/json';
    init.body = JSON.stringify(body);
  }
  const res = await fetch(path, init);
  const data = await res.json().catch(() => null);
  if (!res.ok) throw new ApiError(res.status, data?.error ?? `HTTP ${res.status}`);
  return data;
}

const enc = encodeURIComponent;

export const api = {
  listBoards: () => request('GET', '/boards'),
  getBoard: (slug) => request('GET', `/boards/${enc(slug)}`),
  createBoard: (board) => request('POST', '/boards', board),
  updateBoard: (slug, patch) => request('PATCH', `/boards/${enc(slug)}`, patch),
  replaceColumns: (slug, columns) => request('PUT', `/boards/${enc(slug)}/columns`, columns),

  listTasks: (board) => request('GET', `/tasks?board=${enc(board)}`),
  getTask: (key) => request('GET', `/tasks/${enc(key)}`),
  createTask: (task) => request('POST', '/tasks', task),
  updateTask: (key, patch) => request('PATCH', `/tasks/${enc(key)}`, patch),

  listChannels: () => request('GET', '/channels'),
  createChannel: (name) => request('POST', '/channels', { name }),
  listMessages: (channel) => request('GET', `/channels/${enc(channel)}/messages`),
  postMessage: (channel, msg) => request('POST', `/channels/${enc(channel)}/messages`, msg),

  callConfig: () => request('GET', '/call-config'),
  activeCalls: () => request('GET', '/calls'),
};
