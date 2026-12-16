// "New ticket" form of the board; the huddle's own form passes `withPriority={false}` and its own submit.
import type { Board, NewTask } from '../../api/types';
import { FormDialog, type Field } from '../../components/FormDialog';
import { useUserName } from '../auth/session';
import { isPriority, PRIORITIES } from '../task/fields';

interface TaskFormDialogProps {
  board: Board;
  title?: string;
  /** Column preselected in the form; the first column when null. */
  status?: string | null;
  withPriority?: boolean;
  onSubmit: (task: NewTask) => Promise<unknown>;
  onClose: () => void;
}

export function TaskFormDialog({ board, title = 'New ticket', status = null, withPriority = true, onSubmit, onClose }: TaskFormDialogProps) {
  const user = useUserName();
  const fields: Field[] = [
    { name: 'title', label: 'Title', required: true },
    { name: 'description', label: 'Description', type: 'textarea' },
    { name: 'assignee', label: 'Assignee', value: user },
    {
      name: 'status', label: 'Column', type: 'select', value: status ?? board.columns[0]?.key,
      options: board.columns.map((c) => ({ value: c.key, label: c.name })),
    },
  ];
  if (withPriority) fields.push({ name: 'priority', label: 'Priority', type: 'select', value: 'medium', options: PRIORITIES });
  return (
    <FormDialog
      title={title}
      submitLabel="Create ticket"
      fields={fields}
      onClose={onClose}
      onSubmit={(v) => {
        const priority = v.priority ?? '';
        return onSubmit({
          board: board.slug,
          title: v.title ?? '',
          description: v.description ?? '',
          status: v.status,
          assignee: (v.assignee ?? '').trim() || null,
          ...(isPriority(priority) ? { priority } : {}),
        });
      }}
    />
  );
}
