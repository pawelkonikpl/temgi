// Use cases of the channel view.
import { api } from '../../api/endpoints';
import { keys } from '../../api/keys';
import { queryClient } from '../../api/query-client';

export async function postMessage(channel: string, body: string): Promise<void> {
  await api.postMessage(channel, body);
  await queryClient.invalidateQueries({ queryKey: keys.messages(channel) });
}
