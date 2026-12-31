import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [svelte()],
  // Mantém visíveis os erros do Rust no terminal do "tauri dev".
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: { ignored: ['**/src-tauri/**'] },
  },
  // O WebView2 é baseado no Chromium e se atualiza sozinho.
  build: {
    target: 'chrome111',
    // O Vite embute arquivos pequenos no código como `data:`, e a regra de segurança
    // do app (`csp`) não deixa tocar áudio assim: só falharia na versão compilada.
    assetsInlineLimit: (file) => (file.endsWith('.wav') ? false : undefined),
  },
});
