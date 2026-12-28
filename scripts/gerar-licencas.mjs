// Junta em um arquivo as licenças de todas as bibliotecas que vão dentro do gm72.
// Rode "npm run licencas" depois de mudar alguma dependência.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const raiz = join(dirname(fileURLToPath(import.meta.url)), '..');
const destino = join(raiz, 'src-tauri', 'licenses', 'Bibliotecas.txt');

function textosDeLicenca(pasta) {
  return readdirSync(pasta)
    .filter((nome) => /^(licen[cs]e|copying|notice|copyright|unlicense)/i.test(nome) && !/\.(rs|json|html)$/i.test(nome))
    .flatMap((nome) => {
      try {
        return [readFileSync(join(pasta, nome), 'utf8').trim()];
      } catch {
        return []; // "LICENSES" às vezes é uma pasta.
      }
    });
}

/** Bibliotecas do Rust que entram no programa para Windows (sem as de build e de teste). */
function bibliotecasRust() {
  const plataforma = 'x86_64-pc-windows-msvc';
  const saida = execFileSync(
    'cargo',
    ['metadata', '--format-version', '1', '--locked', '--filter-platform', plataforma],
    { cwd: join(raiz, 'src-tauri'), maxBuffer: 256 * 1024 * 1024, encoding: 'utf8' },
  );
  const { packages, resolve } = JSON.parse(saida);
  const nos = new Map(resolve.nodes.map((no) => [no.id, no]));
  const usadas = new Set();
  const visitar = (id) => {
    if (usadas.has(id)) return;
    usadas.add(id);
    for (const dependencia of nos.get(id).deps) {
      if (dependencia.dep_kinds.some(({ kind }) => kind === null)) visitar(dependencia.pkg);
    }
  };
  visitar(resolve.root);
  return packages
    .filter(({ id }) => usadas.has(id) && id !== resolve.root)
    .map((pacote) => ({
      nome: `${pacote.name} ${pacote.version}`,
      licenca: pacote.license ?? 'ver texto',
      endereco: pacote.repository ?? '',
      textos: textosDeLicenca(dirname(pacote.manifest_path)),
    }));
}

/** Bibliotecas da interface que ficam no resultado do build. */
function bibliotecasDaInterface() {
  return ['@lichess-org/chessground', '@tauri-apps/api', 'svelte'].map((nome) => {
    const pasta = join(raiz, 'node_modules', nome);
    const pacote = JSON.parse(readFileSync(join(pasta, 'package.json'), 'utf8'));
    const { repository } = pacote;
    return {
      nome: `${nome} ${pacote.version}`,
      licenca: pacote.license,
      endereco: typeof repository === 'string' ? repository : (repository?.url ?? ''),
      textos: existsSync(pasta) ? textosDeLicenca(pasta) : [],
    };
  });
}

const bibliotecas = [...bibliotecasDaInterface(), ...bibliotecasRust()].sort((a, b) => a.nome.localeCompare(b.nome));

// Centenas de bibliotecas repetem os mesmos textos: cada um aparece uma vez só.
const porTexto = new Map();
for (const { nome, textos } of bibliotecas) {
  for (const texto of textos) {
    const chave = texto.replace(/\s+/g, ' ');
    if (!porTexto.has(chave)) porTexto.set(chave, { texto, nomes: [] });
    porTexto.get(chave).nomes.push(nome);
  }
}

const linha = '='.repeat(78);
writeFileSync(
  destino,
  [
    'Bibliotecas usadas pelo gm72 / Libraries used by gm72',
    '',
    ...bibliotecas.map(({ nome, licenca, endereco }) => `${nome} | ${licenca} | ${endereco}`),
    ...[...porTexto.values()].flatMap(({ texto, nomes }) => ['', linha, nomes.join(', '), linha, '', texto]),
    '',
  ].join('\n'),
);
console.log(`${bibliotecas.length} bibliotecas em ${destino}`);
const semTexto = bibliotecas.filter(({ textos }) => textos.length === 0).map(({ nome, licenca }) => `${nome} (${licenca})`);
if (semTexto.length > 0) console.log(`Sem arquivo de licença no pacote: ${semTexto.join(', ')}`);
const semLicenca = bibliotecas.filter(({ licenca }) => licenca === 'ver texto');
if (semLicenca.length > 0) console.log(`Conferir à mão: ${semLicenca.map(({ nome }) => nome).join(', ')}`);
