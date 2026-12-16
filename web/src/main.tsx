// Entry point: global styles, the query cache, the hash router and the app.
import { QueryClientProvider } from '@tanstack/react-query';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { HashRouter } from 'react-router';
import { queryClient } from './api/query-client';
import { App } from './App';
import './styles/index.css';

/** Without the icon font (offline), icons are hidden and text fallbacks shown instead. */
function detectIconFont(): void {
  document.body.classList.add('no-icons');
  document.fonts.load('18px "Material Symbols Outlined"', 'add')
    .then((faces) => { if (faces.length) document.body.classList.remove('no-icons'); })
    .catch(() => {});
}

detectIconFont();
const root = document.getElementById('root');
if (root) {
  createRoot(root).render(
    <StrictMode>
      <QueryClientProvider client={queryClient}>
        <HashRouter>
          <App />
        </HashRouter>
      </QueryClientProvider>
    </StrictMode>,
  );
}
