// Serves the page, and joins those who walk in the same world. One process does both, so one Render web service is enough;
// it must stay one, because the rooms are in its memory.
import { createServer } from 'node:http';
import { readFileSync, readdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { brotliCompressSync, gzipSync, constants } from 'node:zlib';
import { extname, join } from 'node:path';
import { WebSocketServer } from 'ws';
import { Rooms, SAID } from './rooms.js';

const SITE = join(import.meta.dirname, '../site'), PORT = process.env.PORT || 8000;
const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8' };
const MOST_CONNECTIONS = 400, MOST_WORDS = 150, MOST_WAITING = 1 << 20; // in all; each a second; and bytes not yet sent to one of them

/* ---- The page: all of it is read once, and only what was read can be asked for ---- */
const pages = new Map();
for (const name of readdirSync(SITE)) {
  const type = TYPES[extname(name)]; if (!type) continue; let raw = readFileSync(join(SITE, name));
  if (name === 'index.html') raw = Buffer.from(raw.toString().replace('<meta charset="utf-8">', '$&\n<meta name="company" content="walk">')); // which tells the page there is somebody to ask
  const page = { type, raw, br: brotliCompressSync(raw, { params: { [constants.BROTLI_PARAM_QUALITY]: 5 } }), gzip: gzipSync(raw), tag: `"${createHash('sha1').update(raw).digest('base64url')}"` };
  pages.set('/' + name, page); if (name === 'index.html') pages.set('/', page);
}
const server = createServer((ask, answer) => {
  const path = ask.url.split('?')[0]; if (path === '/healthz') { answer.end('ok'); return; }
  const page = pages.get(path); if (!page || !['GET', 'HEAD'].includes(ask.method)) { answer.writeHead(page ? 405 : 404).end(); return; }
  const head = { 'content-type': page.type, 'cache-control': 'no-cache', etag: page.tag, vary: 'accept-encoding' }; if (ask.headers['if-none-match']?.includes(page.tag)) { answer.writeHead(304, head).end(); return; }
  const how = ['br', 'gzip'].find(h => ask.headers['accept-encoding']?.includes(h)), body = how ? page[how] : page.raw; if (how) head['content-encoding'] = how;
  answer.writeHead(200, { ...head, 'content-length': body.length }).end(ask.method === 'HEAD' ? undefined : body);
});

/* ---- The company ---- */
const rooms = new Rooms(), sockets = new WebSocketServer({ noServer: true, maxPayload: 1 << 16, perMessageDeflate: false });
const refuse = (socket, why) => socket.end(`HTTP/1.1 ${why}\r\nConnection: close\r\n\r\n`);
server.on('upgrade', (ask, socket, head) => {
  socket.on('error', () => {}); let url, from; try { url = new URL(ask.url, 'http://x'); from = ask.headers.origin && new URL(ask.headers.origin).host; } catch { return refuse(socket, '400 Bad Request'); }
  if (url.pathname !== '/walk') return refuse(socket, '404 Not Found'); if (from && from !== ask.headers.host) return refuse(socket, '403 Forbidden'); if (sockets.clients.size >= MOST_CONNECTIONS) return refuse(socket, '503 Service Unavailable');
  const room = rooms.of(url.searchParams.get('w') ?? ''); if (!room) return refuse(socket, '400 Bad Request'); if (room.isFull) return refuse(socket, '503 Service Unavailable');
  sockets.handleUpgrade(ask, socket, head, ws => meet(ws, room));
});
function meet(ws, room) {
  ws.isHere = true; let left = MOST_WORDS, at = Date.now();
  const id = room.join(data => { if (ws.readyState !== ws.OPEN) return; if (ws.bufferedAmount > MOST_WAITING) ws.terminate(); else ws.send(data, { binary: typeof data !== 'string' }); });
  ws.on('pong', () => { ws.isHere = true; }); ws.on('error', () => {}); ws.on('close', () => room.leave(id));
  ws.on('message', (data, isBinary) => {
    const now = Date.now(); left = Math.min(MOST_WORDS, left + (now - at) / 1000 * MOST_WORDS); at = now; if (--left < 0) { ws.close(1008, 'too much'); return; }
    if (isBinary) { room.pose(id, data); return; } let word; try { word = JSON.parse(data); } catch { return; }
    if (word?.[0] === 'say' && !SAID.has(word[1])) return; room.hear(id, word, rooms.hasSpace);
  });
}
/** Those who have gone without a word are found out. */
const rounds = setInterval(() => { rooms.forget(); for (const ws of sockets.clients) { if (!ws.isHere) { ws.terminate(); continue; } ws.isHere = false; ws.ping(); } }, 30_000);

server.listen(PORT, '0.0.0.0', () => console.log(`Walking on port ${server.address().port}`));
process.on('SIGTERM', () => { clearInterval(rounds); server.close(); for (const ws of sockets.clients) ws.close(1012, 'back soon'); setTimeout(() => process.exit(0), 2000).unref(); });
