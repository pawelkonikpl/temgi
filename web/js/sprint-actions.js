// Use cases around sprints: create, start/close, and assign a task from the task view.
import { reloadSprints, updateTask } from './actions.js';
import { api } from './api.js';

/** Creates a sprint on `board` (a slug) and opens it. */
export async function createSprint(board, input) {
  const sprint = await api.createSprint(board, input);
  await reloadSprints();
  location.hash = `#/boards/${board}/sprints/${sprint.id}`;
}

/** Changes a sprint's state; rejects with the API error (409 when another sprint is active). */
export async function setSprintState(id, state) {
  await api.updateSprint(id, { state });
  await reloadSprints();
}

/** `sprint` is an id, or '' to take the task out of its sprint. */
export function assignSprint(key, sprint) {
  return updateTask(key, { sprint });
}
