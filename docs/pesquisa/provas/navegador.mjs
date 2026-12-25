// O Edge que já vem no Windows, sem janela e sem som, guiado pelo protocolo de depuração dele. Perfil descartável, e
// nenhum pacote para instalar. provas.mjs, olhar.mjs e imagens.mjs usam daqui.
// LEVE é por causa de quem está usando o computador. Mesmo sem janela, o Edge põe as abas dele no Alt+Tab do Windows 11, e só
// desligar esse recurso resolve. O resto baixa de 16 programas e 860 MB para 6 e 350, sem tocar na placa de vídeo.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import zlib from 'node:zlib';
import { pathToFileURL } from 'node:url';
import { AQUI } from '../casa.mjs';

export const QUADRO = pathToFileURL(path.join(AQUI, 'index.html')).href;
export const dorme = (ms) => new Promise((r) => setTimeout(r, ms));
/** Limite de espera. Não segura o programa: o relógio que não venceu deixaria o node preso até ele vencer. */
const limite = (ms) => new Promise((r) => { setTimeout(r, ms).unref(); });

const LEVE = ['--disable-features=msWindowTabManagerPublic', '--disable-gpu', '--in-process-gpu', '--renderer-process-limit=1', '--disable-component-extensions-with-background-pages'];
let edge = null, porta = 0, perfil = '';
async function liga() {
  if (edge) return;
  const exe = [process.env['ProgramFiles(x86)'], process.env.ProgramFiles].filter(Boolean).map((p) => path.join(p, 'Microsoft/Edge/Application/msedge.exe')).find((p) => fs.existsSync(p));
  if (!exe) throw new Error('não achei o Microsoft Edge em Program Files');
  perfil = fs.mkdtempSync(path.join(os.tmpdir(), 'quadro-'));
  edge = spawn(exe, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${perfil}`, '--no-first-run', '--no-default-browser-check', '--disable-extensions', '--disable-sync', '--disable-component-update', '--disable-background-networking', '--mute-audio', '--hide-scrollbars', ...LEVE, 'about:blank'], { stdio: 'ignore', env: { ...process.env, TEMP: perfil, TMP: perfil } }); // o que ele deixa para trás some com o perfil
  try { os.setPriority(edge.pid, os.constants.priority.PRIORITY_BELOW_NORMAL); } catch { /* segue na normal */ }
  process.once('exit', () => edge?.kill()); // se a prova cair no meio, o Edge não fica para trás
  for (let i = 0; i < 100 && !porta; i++) { await dorme(150); try { porta = +fs.readFileSync(path.join(perfil, 'DevToolsActivePort'), 'utf8').split('\n')[0]; } catch { /* subindo */ } }
  if (!porta) throw new Error('o Edge não subiu em 15 segundos');
}
const liga2 = async (url) => { const ws = new WebSocket(url); await new Promise((r, x) => { ws.onopen = r; ws.onerror = x; }); return ws; };
/** Fecha só o Edge que este módulo abriu. */
export async function desliga() {
  if (!edge) return;
  const saiu = new Promise((r) => edge.once('exit', r)), ws = await liga2((await (await fetch(`http://127.0.0.1:${porta}/json/version`)).json()).webSocketDebuggerUrl);
  ws.send('{"id":1,"method":"Browser.close"}'); await Promise.race([saiu, limite(4000)]); edge.kill(); edge = null; porta = 0; // às vezes ele passa dos 4 s, e o perfil de 10 MB ficava para trás
  try { fs.rmSync(perfil, { recursive: true, force: true, maxRetries: 12, retryDelay: 200 }); } catch { /* o Windows ainda segura um arquivo: é pasta temporária */ }
}

const TECLA = { Escape: 27, Tab: 9, Enter: 13, PageUp: 33, PageDown: 34, ArrowLeft: 37, ArrowUp: 38, ArrowRight: 39, ArrowDown: 40 };

/** Abre o quadro em uma aba nova. `movel` é celular com dedo; `antes` é script que roda antes do da página. */
export async function abre({ url = QUADRO, w = 1366, h = 768, movel = false, calma = false, semScript = false, semInternet = false, antes = '' } = {}) {
  await liga();
  const alvo = await (await fetch(`http://127.0.0.1:${porta}/json/new?about:blank`, { method: 'PUT' })).json(), ws = await liga2(alvo.webSocketDebuggerUrl);
  let n = 0; const fila = new Map(), queixas = [], ouve = new Map();
  ws.onmessage = ({ data }) => {
    const { id, result, error, method, params } = JSON.parse(data);
    if (id) { const [bom, mau] = fila.get(id); fila.delete(id); if (error) mau(new Error(error.message)); else bom(result); return; }
    if (method === 'Runtime.exceptionThrown') queixas.push(params.exceptionDetails.exception?.description ?? params.exceptionDetails.text);
    if (method === 'Log.entryAdded' && /error|warning/.test(params.entry.level)) queixas.push(`${params.entry.text} ${params.entry.url ?? ''}`);
    ouve.get(method)?.();
  };
  const manda = (method, params = {}) => new Promise((...r) => { fila.set(++n, r); ws.send(JSON.stringify({ id: n, method, params })); });
  const tamanho = (width, height, mobile = movel) => manda('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile });
  await Promise.all(['Page', 'Runtime', 'Log', 'Network'].map((d) => manda(`${d}.enable`))); await tamanho(w, h);
  if (movel) await manda('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 });
  if (calma) await manda('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
  if (semScript) await manda('Emulation.setScriptExecutionDisabled', { value: true });
  if (semInternet) await manda('Network.emulateNetworkConditions', { offline: true, latency: 0, downloadThroughput: 0, uploadThroughput: 0 }); // barrar 'http://*' pegaria até o xmlns de um SVG embutido no tema
  if (antes) await manda('Page.addScriptToEvaluateOnNewDocument', { source: antes });
  const carrega = async (faz) => { const pronto = new Promise((r) => { ouve.set('Page.loadEventFired', r); }); await faz(); await Promise.race([pronto, limite(30000)]); await dorme(400); };
  await carrega(() => manda('Page.navigate', { url }));

  const js = async (expression) => { const r = await manda('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }); if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text); return r.result.value; };
  const mouse = (type, x, y, mais) => manda('Input.dispatchMouseEvent', { type, x, y, button: 'left', buttons: type === 'mouseReleased' ? 0 : 1, clickCount: 1, ...mais });
  const passa = (x, y) => mouse('mouseMoved', x, y, { button: 'none', buttons: 0 });
  const tecla = async (key) => { const k = { key, code: key, windowsVirtualKeyCode: TECLA[key] ?? key.toUpperCase().charCodeAt(0) }; await manda('Input.dispatchKeyEvent', { type: 'keyDown', ...k, ...(key.length === 1 ? { text: key } : key === 'Enter' ? { text: '\r' } : {}) }); await manda('Input.dispatchKeyEvent', { type: 'keyUp', ...k }); };
  const dedo = (type, ...pontos) => manda('Input.dispatchTouchEvent', { type, touchPoints: pontos.map(([x, y]) => ({ x, y })) });
  /** O meio de um elemento, na tela. */
  const meio = (s) => js(`(() => { const r = document.querySelector(${JSON.stringify(s)}).getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()`);
  return {
    js, manda, tamanho, tecla, passa, dedo, meio, erros: () => queixas,
    /** Roda uma função daqui dentro da página. Ela só enxerga o que recebe. */
    la: (f, ...args) => js(`(${f})(...${JSON.stringify(args)})`),
    recarrega: () => carrega(() => manda('Page.reload')),
    async clica(...onde) { const [x, y] = onde.length > 1 ? onde : await meio(onde[0]); await passa(x, y); await mouse('mousePressed', x, y); await mouse('mouseReleased', x, y); await dorme(120); },
    async toca(s) { await js(`document.querySelector(${JSON.stringify(s)}).scrollIntoView({ block: 'center', inline: 'center', behavior: 'instant' })`); await dorme(120); await dedo('touchStart', await meio(s)); await dedo('touchEnd'); await dorme(420); },
    async arrasta([x, y], [a, b], passos = 20) { await passa(x, y); await mouse('mousePressed', x, y); for (let i = 1; i <= passos; i++) { await mouse('mouseMoved', x + ((a - x) * i) / passos, y + ((b - y) * i) / passos); await dorme(12); } await mouse('mouseReleased', a, b); },
    roda: (x, y, deltaY) => manda('Input.dispatchMouseEvent', { type: 'mouseWheel', x, y, deltaX: 0, deltaY }),
    /** Espera a câmera pousar. */
    async pousa() { do await dorme(60); while (await js('QUADRO.voando')); await dorme(200); },
    /** Vai a um painel sem voar. */
    async vai(id) { await js(`QUADRO.pula('${id}', true)`); await dorme(220); },
    async foto(arquivo, clip) { const { data } = await manda('Page.captureScreenshot', { format: 'jpeg', quality: 88, ...(clip && { clip: { scale: 1, ...clip }, captureBeyondViewport: true }) }); fs.mkdirSync(path.dirname(arquivo), { recursive: true }); fs.writeFileSync(arquivo, Buffer.from(data, 'base64')); },
    pixels: async () => abrePng(Buffer.from((await manda('Page.captureScreenshot', { format: 'png' })).data, 'base64')),
    async fecha() { await fetch(`http://127.0.0.1:${porta}/json/close/${alvo.id}`); ws.close(); },
  };
}

/** PNG de 8 bits, sem entrelace, que é o que o navegador entrega: largura, canais e os bytes. */
function abrePng(b) {
  const w = b.readUInt32BE(16), h = b.readUInt32BE(20), k = b[25] === 6 ? 4 : 3, L = w * k, partes = [];
  for (let p = 8; p < b.length; p += 12 + b.readUInt32BE(p)) if (b.toString('latin1', p + 4, p + 8) === 'IDAT') partes.push(b.subarray(p + 8, p + 8 + b.readUInt32BE(p)));
  const cru = zlib.inflateSync(Buffer.concat(partes)), d = Buffer.alloc(L * h);
  for (let y = 0; y < h; y++) {
    const f = cru[y * (L + 1)], de = y * (L + 1) + 1, o = y * L;
    for (let i = 0; i < L; i++) {
      const a = i < k ? 0 : d[o + i - k], c = y ? d[o + i - L] : 0, e = i < k || !y ? 0 : d[o + i - L - k];
      let v = 0; if (f === 1) v = a; else if (f === 2) v = c; else if (f === 3) v = (a + c) >> 1; else if (f === 4) { const pa = Math.abs(c - e), pb = Math.abs(a - e), pc = Math.abs(a + c - 2 * e); v = pa <= pb && pa <= pc ? a : pb <= pc ? c : e; }
      d[o + i] = cru[de + i] + v;
    }
  }
  return { w, h, k, d };
}
