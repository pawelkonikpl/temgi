// My chosen status, kept in localStorage so it survives a reload.

const STORAGE_KEY = 'temgi.status';
const CHOSEN = ['online', 'focus', 'away'] as const;

export type ChosenStatus = (typeof CHOSEN)[number];

export interface MyStatus {
  status: ChosenStatus;
  text: string;
}

function isChosen(value: unknown): value is ChosenStatus {
  return CHOSEN.some((c) => c === value);
}

/** Online with no text when nothing valid is saved. */
export function loadMyStatus(): MyStatus {
  try {
    const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? 'null') as Partial<MyStatus> | null;
    if (saved && isChosen(saved.status)) return { status: saved.status, text: saved.text ?? '' };
  } catch { /* ignore a corrupt value */ }
  return { status: 'online', text: '' };
}

export function saveMyStatus(myStatus: MyStatus): void {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(myStatus));
}
