// Builds the UI into web/dist, which the Rust server serves at `/` (WEB_DIR).
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [react()],
  build: { outDir: 'dist', emptyOutDir: true },
});
