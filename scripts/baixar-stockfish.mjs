// Baixa o Stockfish oficial (release sf_19), confere o SHA-256 e deixa o
// executável onde o Tauri espera encontrá-lo. Se ele já estiver lá e intacto,
// não faz nada, então pode ser rodado quantas vezes quiser.
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

// Um item por plataforma. Para um port, basta acrescentar a entrada correspondente.
const PACOTES = {
  'win32-x64': {
    arquivo: 'stockfish-windows-x86-64-universal.zip',
    sha256Pacote: '3c8bf1f9ea66a09350a40df4f632288285ac206d99f33ab5842c408fc30b48a7',
    executavel: 'stockfish/stockfish-windows-x86-64-universal.exe',
    sha256Executavel: '45bc8e4969147db9c2eb533810637994619bff0eacc81ccfd9854394901bcbd0',
    // O Tauri exige o nome da plataforma no final do nome do arquivo.
    destino: 'stockfish-x86_64-pc-windows-msvc.exe',
  },
};

const pacote = PACOTES[`${process.platform}-${process.arch}`];
if (!pacote) {
  console.error(`Plataforma ainda não suportada: ${process.platform}-${process.arch}`);
  process.exit(1);
}

const raiz = join(dirname(fileURLToPath(import.meta.url)), '..');
const destino = join(raiz, 'src-tauri', 'binaries', pacote.destino);
const sha256 = (dados) => createHash('sha256').update(dados).digest('hex');

if (existsSync(destino) && sha256(readFileSync(destino)) === pacote.sha256Executavel) {
  console.log('Stockfish 19 já está no lugar e o SHA-256 confere.');
  process.exit(0);
}

const url = `https://github.com/official-stockfish/Stockfish/releases/download/sf_19/${pacote.arquivo}`;
console.log(`Baixando ${url}`);
const resposta = await fetch(url);
if (!resposta.ok) throw new Error(`O download falhou: HTTP ${resposta.status}`);
const dados = Buffer.from(await resposta.arrayBuffer());
if (sha256(dados) !== pacote.sha256Pacote) {
  throw new Error('O SHA-256 do pacote não confere. Nada foi instalado.');
}

const temporaria = mkdtempSync(join(tmpdir(), 'gm72-stockfish-'));
try {
  writeFileSync(join(temporaria, 'pacote.zip'), dados);
  // O tar do próprio Windows (bsdtar) abre zip. O caminho completo evita pegar o tar do Git.
  const tar = join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe');
  execFileSync(tar, ['-xf', 'pacote.zip', pacote.executavel], { cwd: temporaria });
  const extraido = join(temporaria, pacote.executavel);
  if (sha256(readFileSync(extraido)) !== pacote.sha256Executavel) {
    throw new Error('O SHA-256 do executável não confere. Nada foi instalado.');
  }
  mkdirSync(dirname(destino), { recursive: true });
  copyFileSync(extraido, destino);
  console.log(`Stockfish 19 pronto em ${destino}`);
} finally {
  rmSync(temporaria, { recursive: true, force: true });
}
