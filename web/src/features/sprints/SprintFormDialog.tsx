// "New sprint" form; the board defaults to the open one, else the first board.
import { useNavigate } from 'react-router';
import { useBoards } from '../../api/queries';
import { FormDialog } from '../../components/FormDialog';
import { paths } from '../../lib/routes';
import { createSprint } from './actions';

export function SprintFormDialog({ board, onClose }: { board: string | null; onClose: () => void }) {
  const boards = useBoards().data ?? [];
  const navigate = useNavigate();
  return (
    <FormDialog
      title="New sprint"
      submitLabel="Create sprint"
      onClose={onClose}
      fields={[
        {
          name: 'board', label: 'Board', type: 'select', value: board ?? boards[0]?.slug,
          options: boards.map((b) => ({ value: b.slug, label: b.name })),
        },
        { name: 'name', label: 'Name', required: true, placeholder: 'Sprint 31' },
        { name: 'start_date', label: 'Start', type: 'date', required: true },
        { name: 'end_date', label: 'End', type: 'date', required: true },
      ]}
      onSubmit={async (v) => {
        const slug = v.board ?? '';
        const sprint = await createSprint(slug, {
          name: (v.name ?? '').trim(), start_date: v.start_date ?? '', end_date: v.end_date ?? '',
        });
        void navigate(paths.sprint(slug, sprint.id));
      }}
    />
  );
}
