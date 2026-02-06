import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  optimizeDeps: {
    exclude: ['lucide-react', '@tauri-apps/api'],
  },
  build: {
    target: 'es2021',
    minify: 'terser',
    sourcemap: false,
    rollupOptions: {
      external: ['@tauri-apps/api', '@tauri-apps/api/tauri'],
    },
  },
});
