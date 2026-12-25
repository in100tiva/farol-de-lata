// Serve esta pasta em http://127.0.0.1:4197, para ver o quadro dentro de um programa que corta a internet de página
// aberta pelo caminho: por aqui as fotos dos outros jogos aparecem. No navegador comum não precisa: dois cliques no
// index.html. Só esta máquina enxerga, só leitura, e nada fora da pasta.
//
//   node servir.mjs [porta]
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { AQUI } from './casa.mjs';

const TIPO = { '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8', '.jpg': 'image/jpeg', '.woff2': 'font/woff2', '.ttf': 'font/ttf' };

const servidor = http.createServer((pede, manda) => {
  const nega = (n) => { manda.writeHead(n); manda.end(); };
  let alvo; try { alvo = path.join(AQUI, decodeURIComponent(new URL(pede.url, 'http://x').pathname)); } catch { return nega(400); }
  if (alvo === AQUI + path.sep) alvo = path.join(AQUI, 'index.html');
  const tipo = TIPO[path.extname(alvo).toLowerCase()];
  if (pede.method !== 'GET' || !tipo || !alvo.startsWith(AQUI + path.sep)) return nega(404);
  fs.readFile(alvo, (erro, corpo) => { if (erro) return nega(404); manda.writeHead(200, { 'content-type': tipo, 'cache-control': 'no-store' }); manda.end(corpo); });
});
servidor.on('error', (e) => { console.error(`Parei: ${e.code === 'EADDRINUSE' ? `a porta ${e.port} já está ocupada. Escolha outra: node servir.mjs 4198` : e.message}`); process.exit(1); });
servidor.listen(+(process.argv[2] ?? 4197), '127.0.0.1', () => console.log(`quadro em http://127.0.0.1:${servidor.address().port}`));
