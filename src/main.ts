import '@lichess-org/chessground/assets/chessground.base.css';
import '@lichess-org/chessground/assets/chessground.cburnett.css';
import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import { app } from './lib/stores/app.svelte';

// No app instalado, recarregar a página ou abrir o menu do navegador só atrapalharia.
if (import.meta.env.PROD) {
  addEventListener('contextmenu', (event) => {
    if (!(event.target instanceof HTMLElement && event.target.closest('textarea, input'))) event.preventDefault();
  });
  addEventListener('keydown', (event) => {
    if (event.key === 'F5' || (event.ctrlKey && event.key.toLowerCase() === 'r')) event.preventDefault();
  });
}

// O idioma precisa estar definido antes do primeiro texto aparecer.
app
  .load()
  .catch((error: unknown) => console.error(error))
  .finally(() => mount(App, { target: document.getElementById('app')! }));
