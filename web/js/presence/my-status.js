// My chosen status, kept in localStorage so it survives a reload.

const STORAGE_KEY = 'temgi.status';
const CHOSEN = ['online', 'focus', 'away'];

/** { status: 'online'|'focus'|'away', text }; Online with no text when nothing valid is saved. */
export function loadMyStatus() {
  try {
    const saved = JSON.parse(localStorage.getItem(STORAGE_KEY));
    if (saved && CHOSEN.includes(saved.status)) return { status: saved.status, text: saved.text ?? '' };
  } catch { /* ignore a corrupt value */ }
  return { status: 'online', text: '' };
}

export function saveMyStatus(myStatus) {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(myStatus));
}
