// Shown instead of the app while nobody is signed in (or the session expired).
import { Icon } from '../../components/Icon';
import { login } from './session';

const LOGIN_ERRORS: Record<string, string> = {
  access_denied: 'Sign-in was cancelled.',
  login_expired: 'The sign-in took too long. Please try again.',
};

export function LoginScreen({ expired = false }: { expired?: boolean }) {
  const error = new URLSearchParams(location.search).get('login_error');
  const note = expired
    ? 'Your session has expired. Sign in again to continue.'
    : error && (LOGIN_ERRORS[error] ?? 'Sign-in failed. Please try again.');
  return (
    <main className="login-screen">
      <section className="login-card" aria-labelledby="login-title">
        <h1 id="login-title" className="headline-sm">Sign in to Temgi</h1>
        <p className="body-md text-muted">Boards, chat and huddles for your team. Sign in with your company account.</p>
        {note && <p className="login-error body-md" role="alert">{note}</p>}
        <button className="btn btn-primary" type="button" onClick={login}><Icon name="login" />Sign in</button>
      </section>
    </main>
  );
}
