// "New channel" form.
import { useNavigate } from 'react-router';
import { FormDialog } from '../../components/FormDialog';
import { paths } from '../../lib/routes';
import { createChannel } from '../board/actions';

export function ChannelFormDialog({ onClose }: { onClose: () => void }) {
  const navigate = useNavigate();
  return (
    <FormDialog
      title="New channel"
      submitLabel="Create channel"
      onClose={onClose}
      fields={[{ name: 'name', label: 'Name', required: true, hint: 'a-z, 0-9 and "-"' }]}
      onSubmit={async (v) => {
        const name = await createChannel((v.name ?? '').trim());
        void navigate(paths.channel(name));
      }}
    />
  );
}
