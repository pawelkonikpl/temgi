// Date formatting shared by views.

/** "Dec 10" */
export function shortDate(iso) {
  return new Date(iso).toLocaleDateString([], { month: 'short', day: 'numeric' });
}

/** "just now", "14m ago", "3h ago", "2d ago", then a short date. */
export function timeAgo(iso, now = Date.now()) {
  const minutes = Math.floor((now - new Date(iso).getTime()) / 60000);
  if (minutes < 1) return 'just now';
  if (minutes < 60) return `${minutes}m ago`;
  if (minutes < 24 * 60) return `${Math.floor(minutes / 60)}h ago`;
  if (minutes < 7 * 24 * 60) return `${Math.floor(minutes / (24 * 60))}d ago`;
  return shortDate(iso);
}

/** "Today · 9:55 AM" or "Dec 10 · 9:55 AM" */
export function dayAndTime(iso) {
  const d = new Date(iso);
  const day = d.toDateString() === new Date().toDateString() ? 'Today' : shortDate(iso);
  return `${day} · ${d.toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' })}`;
}
