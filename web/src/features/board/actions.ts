// Use cases of the board and the left rail: each changes data through the API and refreshes the cache.
import { api } from '../../api/endpoints';
import { keys } from '../../api/keys';
import { queryClient } from '../../api/query-client';
import type { Board, Column, NewBoard, NewTask } from '../../api/types';

function replaceBoard(updated: Board): void {
  queryClient.setQueryData<Board[]>(keys.boards, (boards) => boards?.map((b) => (b.slug === updated.slug ? updated : b)));
}

export async function createBoard(input: NewBoard): Promise<Board> {
  const board = await api.createBoard(input);
  await queryClient.invalidateQueries({ queryKey: keys.boards });
  return board;
}

export async function createChannel(name: string): Promise<string> {
  const channel = await api.createChannel(name);
  await queryClient.invalidateQueries({ queryKey: keys.channels });
  return channel.name;
}

/** Replaces the board's columns; rejects with the API error so the dialog can show it. */
export async function saveColumns(slug: string, columns: Column[]): Promise<void> {
  replaceBoard(await api.replaceColumns(slug, columns));
  await queryClient.invalidateQueries({ queryKey: [...keys.allTasks, slug] });
}

export async function linkChannel(slug: string, channel: string): Promise<void> {
  replaceBoard(await api.updateBoard(slug, { channel }));
}

export async function createTask(input: NewTask): Promise<void> {
  await api.createTask(input);
  await queryClient.invalidateQueries({ queryKey: [...keys.allTasks, input.board] });
}

/** Moves a task to another column; the board re-renders from the server's answer either way. */
export async function moveTask(board: string, key: string, status: string): Promise<void> {
  try {
    await api.updateTask(key, { status });
  } finally {
    await queryClient.invalidateQueries({ queryKey: [...keys.allTasks, board] });
  }
}
