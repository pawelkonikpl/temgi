// TanStack Query keys, one place so reads and invalidations agree.

export const keys = {
  me: ['me'] as const,
  boards: ['boards'] as const,
  channels: ['channels'] as const,
  /** Sprints of every board (the left rail lists them all). */
  sprints: ['sprints'] as const,
  boardSprints: (board: string) => ['sprints', board] as const,
  /** Every task list; prefix of the per-board keys. */
  allTasks: ['tasks'] as const,
  tasks: (board: string, sprint: string | null) => ['tasks', board, sprint] as const,
  messages: (channel: string) => ['messages', channel] as const,
  taskContext: (key: string) => ['task-context', key] as const,
  transcripts: (channel: string) => ['transcripts', channel] as const,
  transcript: (id: string) => ['transcript', id] as const,
  activeCalls: ['calls'] as const,
  adminBoards: ['admin', 'boards'] as const,
  directory: (kind: 'group' | 'user', q: string) => ['admin', 'directory', kind, q] as const,
};
