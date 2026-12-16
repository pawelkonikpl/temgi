// Use cases around sprints: create and start/close.
import { api } from '../../api/endpoints';
import { keys } from '../../api/keys';
import { queryClient } from '../../api/query-client';
import type { NewSprint, Sprint, SprintState } from '../../api/types';

/** Creates a sprint on `board` (a slug); the caller opens it. */
export async function createSprint(board: string, input: NewSprint): Promise<Sprint> {
  const sprint = await api.createSprint(board, input);
  await queryClient.invalidateQueries({ queryKey: keys.sprints });
  return sprint;
}

/** Changes a sprint's state; rejects with the API error (409 when another sprint is active). */
export async function setSprintState(id: string, state: SprintState): Promise<void> {
  await api.updateSprint(id, { state });
  await queryClient.invalidateQueries({ queryKey: keys.sprints });
}
