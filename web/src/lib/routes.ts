// Hash routes of the app, the same addresses as before the React rewrite:
// #/boards/<slug>, #/boards/<slug>/sprints/<id>, #/channels/<name>, #/channels/<name>/call, #/tasks/<key>, and #/admin/boards (board settings, admins only).
import { matchPath, useLocation } from 'react-router';

const enc = encodeURIComponent;

export const paths = {
  board: (slug: string) => `/boards/${enc(slug)}`,
  sprint: (slug: string, id: string) => `/boards/${enc(slug)}/sprints/${enc(id)}`,
  channel: (name: string) => `/channels/${enc(name)}`,
  call: (name: string) => `/channels/${enc(name)}/call`,
  task: (key: string) => `/tasks/${enc(key)}`,
  boardSettings: '/admin/boards',
};

export const patterns = {
  board: '/boards/:slug',
  sprint: '/boards/:slug/sprints/:sprintId',
  channel: '/channels/:name',
  call: '/channels/:name/call',
  task: '/tasks/:key',
  boardSettings: '/admin/boards',
};

/** Absolute link to a route, e.g. for the clipboard. */
export function absoluteUrl(path: string): string {
  return `${location.origin}${location.pathname}#${path}`;
}

export type View =
  | { kind: 'board'; board: string; sprint: string | null }
  | { kind: 'channel'; channel: string }
  | { kind: 'call'; channel: string }
  | { kind: 'task'; taskKey: string }
  | { kind: 'admin' }
  | { kind: 'none' };

/** What the center pane shows, from the current address; for the top bar and the nav. */
export function useCurrentView(): View {
  const { pathname } = useLocation();
  const sprint = matchPath(patterns.sprint, pathname)?.params;
  if (sprint?.slug && sprint.sprintId) return { kind: 'board', board: sprint.slug, sprint: sprint.sprintId };
  const board = matchPath(patterns.board, pathname)?.params.slug;
  if (board) return { kind: 'board', board, sprint: null };
  const call = matchPath(patterns.call, pathname)?.params.name;
  if (call) return { kind: 'call', channel: call };
  const channel = matchPath(patterns.channel, pathname)?.params.name;
  if (channel) return { kind: 'channel', channel };
  const taskKey = matchPath(patterns.task, pathname)?.params.key;
  if (taskKey) return { kind: 'task', taskKey };
  if (matchPath(patterns.boardSettings, pathname)) return { kind: 'admin' };
  return { kind: 'none' };
}
