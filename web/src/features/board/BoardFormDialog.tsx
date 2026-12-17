// "New board" form. Columns are typed by the user; nothing is pre-filled.
import { useNavigate } from 'react-router';
import { useChannels } from '../../api/queries';
import { FormDialog } from '../../components/FormDialog';
import { paths } from '../../lib/routes';
import { toKey } from '../../lib/text';
import { createBoard } from './actions';

/** `stay`: keep the current view after creating (Board settings), instead of opening the board. */
export function BoardFormDialog({ onClose, stay = false }: { onClose: () => void; stay?: boolean }) {
  const channels = useChannels().data ?? [];
  const navigate = useNavigate();
  return (
    <FormDialog
      title="New board"
      submitLabel="Create board"
      onClose={onClose}
      fields={[
        { name: 'name', label: 'Name', required: true },
        { name: 'slug', label: 'Slug', hint: 'Used in the URL. Leave empty to derive it from the name.' },
        { name: 'columns', label: 'Columns', required: true, hint: 'Comma-separated, left to right.' },
        {
          name: 'channel', label: 'Linked channel', type: 'select', value: '',
          options: [{ value: '', label: '— none —' }, ...channels.map((c) => ({ value: c.name, label: `#${c.name}` }))],
        },
      ]}
      onSubmit={async (v) => {
        const name = (v.name ?? '').trim();
        const board = await createBoard({
          name,
          slug: (v.slug ?? '').trim() || toKey(name, '-'),
          channel: v.channel || null,
          columns: (v.columns ?? '').split(',').map((n) => n.trim()).filter(Boolean)
            .map((col) => ({ key: toKey(col), name: col })),
        });
        if (!stay) void navigate(paths.board(board.slug));
      }}
    />
  );
}
