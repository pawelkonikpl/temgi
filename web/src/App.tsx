// Sign-in gate: the sign-in card while nobody is signed in or the session expired, else the app.
import { useEffect } from 'react';
import { setUnauthenticatedHandler } from './api/client';
import { Toaster } from './components/Toaster';
import { LoginScreen } from './features/auth/LoginScreen';
import { useMe } from './features/auth/session';
import { Shell } from './features/layout/Shell';
import { markSessionExpired, useSessionStore } from './store/session';

export function App() {
  const me = useMe();
  const expired = useSessionStore((s) => s.expired);

  useEffect(() => {
    setUnauthenticatedHandler(markSessionExpired);
    if (location.search.includes('login_error') && me.data) {
      history.replaceState(null, '', location.pathname + location.hash);
    }
  }, [me.data]);

  let body;
  if (me.isPending || me.isError) body = null; // a failed check is toasted by the query cache
  else if (expired || !me.data) body = <LoginScreen expired={expired} />;
  else body = <Shell me={me.data} />;
  return (
    <>
      {body}
      <Toaster />
    </>
  );
}
