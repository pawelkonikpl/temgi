// "Link a channel": the channel shown next to the board.
import { useChannels } from '../../api/queries';
import type { Board } from '../../api/types';
import { FormDialog } from '../../components/FormDialog';
import { linkChannel } from './actions';

export function ChannelLinkDialog({ board, onClose }: { board: Board; onClose: () => void }) {
  const channels = useChannels().data ?? [];
  return (
    <FormDialog
      title="Link a channel"
      onClose={onClose}
      fields={[{
        name: 'channel', label: 'Channel shown next to this board', type: 'select', value: board.channel ?? '',
        options: [{ value: '', label: '— none —' }, ...channels.map((c) => ({ value: c.name, label: `#${c.name}` }))],
      }]}
      onSubmit={(v) => linkChannel(board.slug, v.channel ?? '')}
    />
  );
}
