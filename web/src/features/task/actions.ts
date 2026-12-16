// Use cases of the task view: each changes the task through the API and reloads its context.
import { api } from '../../api/endpoints';
import { keys } from '../../api/keys';
import { queryClient } from '../../api/query-client';
import type { TaskPatch } from '../../api/types';

async function reloadContext(key: string): Promise<void> {
  await queryClient.invalidateQueries({ queryKey: keys.taskContext(key) });
}

/** Saves task fields (status, assignee, priority, labels, sprint); board lists refetch when next shown. */
export async function updateTask(key: string, patch: TaskPatch): Promise<void> {
  await api.updateTask(key, patch);
  await reloadContext(key);
  void queryClient.invalidateQueries({ queryKey: keys.allTasks });
  if (patch.sprint !== undefined) void queryClient.invalidateQueries({ queryKey: keys.sprints });
}

export async function addCriterion(key: string, text: string): Promise<void> {
  await api.addCriterion(key, text);
  await reloadContext(key);
}

export async function setCriterionDone(key: string, id: string, done: boolean): Promise<void> {
  await api.updateCriterion(key, id, { done });
  await reloadContext(key);
}

export async function deleteCriterion(key: string, id: string): Promise<void> {
  await api.deleteCriterion(key, id);
  await reloadContext(key);
}

export async function addComment(key: string, body: string): Promise<void> {
  await api.addComment(key, body);
  await reloadContext(key);
}

/** Pins a finished huddle transcript to the task. */
export async function pinTranscript(key: string, transcriptId: string): Promise<void> {
  await api.pinTranscript(key, transcriptId);
  await reloadContext(key);
}
