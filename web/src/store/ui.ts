// Client-only state of the board view and the shell: filter, search and the last opened board.
import { create } from 'zustand';

export type FilterId = 'all' | 'mine' | 'unassigned' | 'discussed';

interface UiState {
  filter: FilterId;
  /** Search text applied to the board's cards. */
  query: string;
  /** Slug and sprint of the last board view; the nav's "My tickets" and new sprints use them. */
  lastBoard: string | null;
  lastSprint: string | null;
  /** The transcript shown in the transcript dialog, if any. */
  transcriptId: string | null;
}

export const useUiStore = create<UiState>(() => ({
  filter: 'all',
  query: '',
  lastBoard: null,
  lastSprint: null,
  transcriptId: null,
}));

export const setFilter = (filter: FilterId) => useUiStore.setState({ filter });
export const setQuery = (query: string) => useUiStore.setState({ query });
export const openTranscript = (transcriptId: string) => useUiStore.setState({ transcriptId });
export const closeTranscript = () => useUiStore.setState({ transcriptId: null });
