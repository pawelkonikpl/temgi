// Tiny DOM builder. Text is always set via text nodes, never innerHTML, so API data cannot inject markup.

/**
 * h('button', { class: 'btn', onclick: fn }, 'Save') -> HTMLButtonElement
 * Attributes starting with "on" become event listeners; null/false attributes are skipped.
 */
export function h(tag, attrs = {}, ...children) {
  const el = document.createElement(tag);
  for (const [name, value] of Object.entries(attrs)) {
    if (value === null || value === undefined || value === false) continue;
    if (name.startsWith('on')) el.addEventListener(name.slice(2), value);
    else if (name in el && name !== 'list') el[name] = value;
    else el.setAttribute(name, value === true ? '' : value);
  }
  append(el, children);
  return el;
}

function append(el, children) {
  for (const child of children.flat()) {
    if (child === null || child === undefined || child === false) continue;
    el.append(child instanceof Node ? child : document.createTextNode(String(child)));
  }
}

/** Replaces all children of `el`. */
export function mount(el, ...children) {
  el.replaceChildren();
  append(el, children);
}

/** Up to two initials for an avatar placeholder. */
export function initials(name) {
  return (name || '?').trim().split(/\s+/).slice(0, 2).map((p) => p[0].toUpperCase()).join('');
}

/** Lowercase identifier from a display name: "In Review" -> "in_review". */
export function toKey(name, separator = '_') {
  return name.trim().toLowerCase().normalize('NFKD').replace(/[^\w\s-]/g, '')
    .replace(/[\s_-]+/g, separator).replace(new RegExp(`^\\${separator}+|\\${separator}+$`, 'g'), '')
    .slice(0, 50);
}

/** Material Symbols icon; decorative, so hidden from assistive tech. */
export function icon(name, extraClass = '') {
  return h('span', { class: `msym ${extraClass}`.trim(), 'aria-hidden': 'true' }, name);
}

/** "Elena Vance" -> "Elena V.", single names stay as they are. */
export function shortName(name) {
  const parts = (name || '').trim().split(/\s+/);
  return parts.length > 1 ? `${parts[0]} ${parts[parts.length - 1][0]}.` : parts[0];
}

/** Task keys mentioned in a text, e.g. ["TEM-3"]. */
export function taskKeys(text) {
  return [...new Set(text.match(/\bTEM-\d+\b/g) ?? [])];
}
