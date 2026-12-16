// The app's single QueryClient. Failed reads are shown as a toast, except the ones a view
// handles itself (401 opens the sign-in screen, 404 shows a "not found" state).
import { QueryCache, QueryClient } from '@tanstack/react-query';
import { toast } from '../store/toast';
import { isApiError } from './client';

const MAX_RETRIES = 2;

function shouldRetry(failures: number, err: unknown): boolean {
  if (isApiError(err) && err.status < 500) return false;
  return failures < MAX_RETRIES;
}

export const queryClient = new QueryClient({
  queryCache: new QueryCache({
    onError: (err, query) => {
      if (query.meta?.silent || isApiError(err, 401) || isApiError(err, 404)) return;
      toast(err.message, { error: true });
    },
  }),
  defaultOptions: {
    // Like the old UI: every view refetches when it opens, but not on window focus.
    queries: { retry: shouldRetry, refetchOnWindowFocus: false },
  },
});

declare module '@tanstack/react-query' {
  interface Register {
    queryMeta: { silent?: boolean };
  }
}
