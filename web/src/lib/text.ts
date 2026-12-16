// Small text helpers shared by views.

/** Up to two initials for an avatar placeholder. */
export function initials(name: string | null | undefined): string {
  return (name || '?').trim().split(/\s+/).slice(0, 2).map((p) => p.charAt(0).toUpperCase()).join('');
}

/** Lowercase identifier from a display name: "In Review" -> "in_review". */
export function toKey(name: string, separator = '_'): string {
  return name.trim().toLowerCase().normalize('NFKD').replace(/[^\w\s-]/g, '')
    .replace(/[\s_-]+/g, separator).replace(new RegExp(`^\\${separator}+|\\${separator}+$`, 'g'), '')
    .slice(0, 50);
}

/** "Elena Vance" -> "Elena V.", single names stay as they are. */
export function shortName(name: string): string {
  const parts = name.trim().split(/\s+/);
  const first = parts[0] ?? '';
  const last = parts[parts.length - 1] ?? '';
  return parts.length > 1 ? `${first} ${last.charAt(0)}.` : first;
}

/** Task keys mentioned in a text, e.g. ["TEM-3"]. */
export function taskKeys(text: string): string[] {
  return [...new Set(text.match(/\bTEM-\d+\b/g) ?? [])];
}

/** "1 ticket", "2 tickets". */
export function plural(count: number, one: string, many = `${one}s`): string {
  return `${count} ${count === 1 ? one : many}`;
}
