// Typed endpoints of the REST API, one function per route.
import { request, send } from './client';
import type {
  ActiveCall, AdminBoard, AdminBoardPatch, Board, CallConfig, Channel, Column, CurrentUser, Message, NewBoard, NewSprint, NewTask,
  DirectoryGroup, DirectoryUser, Segment, Sprint, Task, TaskContext, TaskPatch, Transcript,
} from './types';

const enc = encodeURIComponent;

export const api = {
  me: () => request<CurrentUser>('GET', '/auth/me'),
  logout: () => request<{ logout_url: string | null }>('POST', '/auth/logout'),

  listBoards: () => request<Board[]>('GET', '/boards'),
  createBoard: (board: NewBoard) => request<Board>('POST', '/boards', board),
  updateBoard: (slug: string, patch: { channel: string }) => request<Board>('PATCH', `/boards/${enc(slug)}`, patch),
  replaceColumns: (slug: string, columns: Column[]) => request<Board>('PUT', `/boards/${enc(slug)}/columns`, columns),

  /** Admin panel: every board with its access settings, and the Keycloak directory search. */
  adminBoards: () => request<AdminBoard[]>('GET', '/admin/boards'),
  updateAdminBoard: (slug: string, patch: AdminBoardPatch) =>
    request<AdminBoard>('PATCH', `/admin/boards/${enc(slug)}`, patch),
  directoryGroups: (q: string) => request<DirectoryGroup[]>('GET', `/admin/directory/groups?q=${enc(q)}`),
  directoryUsers: (q: string) => request<DirectoryUser[]>('GET', `/admin/directory/users?q=${enc(q)}`),

  /** Tasks of a board; only those of `sprint` (an id) when given. */
  listTasks: (board: string, sprint?: string | null) =>
    request<Task[]>('GET', `/tasks?board=${enc(board)}${sprint ? `&sprint=${enc(sprint)}` : ''}`),
  createTask: (task: NewTask) => request<Task>('POST', '/tasks', task),
  updateTask: (key: string, patch: TaskPatch) => request<Task>('PATCH', `/tasks/${enc(key)}`, patch),
  /** Task with pinned threads, acceptance criteria, comments and transcripts. */
  getTaskContext: (key: string) => request<TaskContext>('GET', `/tasks/${enc(key)}/context`),
  addCriterion: (key: string, text: string) => request<unknown>('POST', `/tasks/${enc(key)}/criteria`, { text }),
  updateCriterion: (key: string, id: string, patch: { done: boolean }) =>
    request<unknown>('PATCH', `/tasks/${enc(key)}/criteria/${enc(id)}`, patch),
  deleteCriterion: (key: string, id: string) => send(`/tasks/${enc(key)}/criteria/${enc(id)}`, { method: 'DELETE' }),
  addComment: (key: string, body: string) => request<unknown>('POST', `/tasks/${enc(key)}/comments`, { body }),

  listAllSprints: () => request<Sprint[]>('GET', '/sprints'),
  listSprints: (board: string) => request<Sprint[]>('GET', `/boards/${enc(board)}/sprints`),
  createSprint: (board: string, sprint: NewSprint) => request<Sprint>('POST', `/boards/${enc(board)}/sprints`, sprint),
  updateSprint: (id: string, patch: { state: Sprint['state'] }) => request<Sprint>('PATCH', `/sprints/${enc(id)}`, patch),

  listChannels: () => request<Channel[]>('GET', '/channels'),
  createChannel: (name: string) => request<Channel>('POST', '/channels', { name }),
  listMessages: (channel: string) => request<Message[]>('GET', `/channels/${enc(channel)}/messages`),
  postMessage: (channel: string, body: string) => request<Message>('POST', `/channels/${enc(channel)}/messages`, { body }),

  callConfig: () => request<CallConfig>('GET', '/call-config'),
  activeCalls: () => request<ActiveCall[]>('GET', '/calls'),
  /** Switches transcription of the channel's huddle; only participants may. */
  setTranscription: (channel: string, on: boolean) => request<unknown>('POST', `/channels/${enc(channel)}/call/transcript`, { on }),
  listTranscripts: (channel: string) => request<Transcript[]>('GET', `/channels/${enc(channel)}/transcripts`),
  getTranscript: (id: string) => request<Transcript>('GET', `/transcripts/${enc(id)}`),
  retrySummary: (id: string) => request<Transcript>('POST', `/transcripts/${enc(id)}/summary`, {}),
  pinTranscript: (key: string, transcriptId: string) =>
    request<unknown>('POST', `/tasks/${enc(key)}/transcripts`, { transcript_id: transcriptId }),

  /** One recorded chunk of the user's own microphone; resolves with the segment, or null for silence. */
  uploadChunk: async (channel: string, blob: Blob, startedAt: number, durationMs: number): Promise<Segment | null> => {
    const form = new FormData();
    form.append('audio', blob, 'chunk.webm');
    form.append('started_at', new Date(startedAt).toISOString());
    form.append('duration_ms', String(Math.max(1, Math.round(durationMs))));
    const res = await send(`/channels/${enc(channel)}/call/transcript/chunks`, { method: 'POST', body: form });
    return res.status === 204 ? null : ((await res.json()) as Segment);
  },
};

export type Api = typeof api;
