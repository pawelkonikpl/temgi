// Read hooks over the REST API. Views call these; the cache is shared by key (see keys.ts).
import { useQuery } from '@tanstack/react-query';
import { api } from './endpoints';
import { keys } from './keys';

const ACTIVE_CALLS_POLL_MS = 10_000;

export const useBoards = () => useQuery({ queryKey: keys.boards, queryFn: api.listBoards });

export const useChannels = () => useQuery({ queryKey: keys.channels, queryFn: api.listChannels });

export const useAllSprints = () => useQuery({ queryKey: keys.sprints, queryFn: api.listAllSprints });

export const useBoardSprints = (board: string) =>
  useQuery({ queryKey: keys.boardSprints(board), queryFn: () => api.listSprints(board) });

/** Tasks of `board` (only the sprint's when `sprint` is set); idle while `board` is null. */
export const useTasks = (board: string | null, sprint: string | null = null, enabled = true) =>
  useQuery({
    queryKey: keys.tasks(board ?? '', sprint),
    queryFn: () => api.listTasks(board ?? '', sprint),
    enabled: enabled && board !== null,
  });

/** Messages of `channel`; idle while it is null. */
export const useMessages = (channel: string | null) =>
  useQuery({
    queryKey: keys.messages(channel ?? ''),
    queryFn: () => api.listMessages(channel ?? ''),
    enabled: channel !== null,
  });

export const useTaskContext = (key: string) =>
  useQuery({ queryKey: keys.taskContext(key), queryFn: () => api.getTaskContext(key) });

export const useTranscript = (id: string) =>
  useQuery({ queryKey: keys.transcript(id), queryFn: () => api.getTranscript(id), meta: { silent: true } });

/** Live huddles of every channel, polled; a failed poll is retried on the next tick. */
export const useActiveCalls = () =>
  useQuery({
    queryKey: keys.activeCalls,
    queryFn: api.activeCalls,
    refetchInterval: ACTIVE_CALLS_POLL_MS,
    meta: { silent: true },
  });
