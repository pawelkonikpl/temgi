// Shown instead of the app while nobody is signed in (or the session expired).
import { h, icon, mount } from '../dom.js';
import { login } from '../auth.js';

const LOGIN_ERRORS = {
  access_denied: 'Sign-in was cancelled.',
  login_expired: 'The sign-in took too long. Please try again.',
};

/** Replaces the whole page with the sign-in card. */
export function showLoginScreen({ expired = false } = {}) {
  const error = new URLSearchParams(location.search).get('login_error');
  const note = expired
    ? 'Your session has expired. Sign in again to continue.'
    : error && (LOGIN_ERRORS[error] ?? 'Sign-in failed. Please try again.');
  mount(document.body,
    h('main', { class: 'login-screen' },
      h('section', { class: 'login-card', 'aria-labelledby': 'login-title' },
        h('div', { class: 'brand' }, h('span', { class: 'headline-sm' }, 'Temgi')),
        h('h1', { id: 'login-title', class: 'headline-sm' }, 'Sign in to Temgi'),
        h('p', { class: 'body-md text-muted' }, 'Boards, chat and huddles for your team. Sign in with your company account.'),
        note && h('p', { class: 'login-error body-md', role: 'alert' }, note),
        h('button', { class: 'btn btn-primary', type: 'button', onclick: login }, icon('login'), 'Sign in'))));
}
