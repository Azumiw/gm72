// Copia o instalador gerado pelo Tauri para instalador/gm72-<versão>.exe, o nome
// usado na página de downloads, e mostra o SHA-256 para quem quiser conferir.
import { createHash } from 'node:crypto';
import { copyFileSync, mkdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const root = join(import.meta.dirname, '..');
const { version } = JSON.parse(readFileSync(join(root, 'src-tauri/tauri.conf.json'), 'utf8'));
const generated = join(root, `src-tauri/target/release/bundle/nsis/gm72_${version}_x64-setup.exe`);
const folder = join(root, 'instalador');
const target = join(folder, `gm72-${version}.exe`);

mkdirSync(folder, { recursive: true });
copyFileSync(generated, target);
console.log(`Instalador: ${target}`);
console.log(`SHA-256: ${createHash('sha256').update(readFileSync(target)).digest('hex')}`);
