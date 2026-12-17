// Use cases of Board settings: each saves through the admin API and refreshes what it affects.
import { api } from '../../api/endpoints';
import { keys } from '../../api/keys';
import { queryClient } from '../../api/query-client';
import type { AdminBoard, AdminBoardPatch } from '../../api/types';

/** Saves a board's name, channel and access; rejects with the API error for the form. */
export async function saveBoardSettings(slug: string, patch: AdminBoardPatch): Promise<AdminBoard> {
  const saved = await api.updateAdminBoard(slug, patch);
  queryClient.setQueryData<AdminBoard[]>(keys.adminBoards, (boards) =>
    boards?.map((b) => (b.slug === saved.slug ? saved : b)));
  await queryClient.invalidateQueries({ queryKey: keys.boards });
  return saved;
}
