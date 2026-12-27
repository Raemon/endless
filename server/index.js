// One process serves the page and joins the walkers. Never run two: the rooms are in its memory.
import { createServer } from 'node:http';
import { WebSocketServer } from 'ws';
import { BUILD, servePage } from './pages.js';
import { Rooms } from './rooms.js';

const PORT = process.env.PORT || 8000;
const MOST_CONNECTIONS = 400, MOST_FROM_ONE_PLACE = 12;
const MOST_BYTES_WAITING = 1 << 20, LONGEST_WORD = 1 << 16;
const HEARTBEAT = 15_000;

/** Bytes a second, and how many at once. All that is sent counts towards what Render allows in a month. */
const FROM_ONE = [20_000, 600_000], TO_ALL = [300_000, 3_000_000];

/** Why a line is closed, as site/link.js knows them. */
const OLD_BUILD = 4001;

function allowance([aSecond, atOnce]) {
  let left = atOnce, at = Date.now();
  return bytes => {
    const now = Date.now();
    left = Math.min(atOnce, left + (now - at) / 1000 * aSecond);
    at = now;
    if (left < bytes) return false;
    left -= bytes;
    return true;
  };
}

const server = createServer(servePage), rooms = new Rooms(), maySend = allowance(TO_ALL);
const sockets = new WebSocketServer({ noServer: true, maxPayload: LONGEST_WORD, perMessageDeflate: false });

/* ---- Letting in ---- */

/** Render puts the walker's own address first. */
const cameFrom = ask => ask.headers['x-forwarded-for']?.split(',')[0].trim() || ask.socket.remoteAddress;
const isFromAnotherSite = ask => !!ask.headers.origin && URL.parse(ask.headers.origin)?.host !== ask.headers.host;
const countFrom = place => [...sockets.clients].filter(ws => ws.place === place).length;

function whyRefused(ask, url) {
  if (url?.pathname !== '/walk') return '404 Not Found';
  if (isFromAnotherSite(ask)) return '403 Forbidden';
  if (sockets.clients.size >= MOST_CONNECTIONS || countFrom(cameFrom(ask)) >= MOST_FROM_ONE_PLACE) return '503 Service Unavailable';
  return null;
}

server.on('upgrade', (ask, socket, head) => {
  const refuse = why => socket.end(`HTTP/1.1 ${why}\r\nConnection: close\r\n\r\n`);
  socket.on('error', () => {});
  const url = URL.parse(ask.url, 'http://here'), why = whyRefused(ask, url);
  if (why) return refuse(why);

  const room = rooms.of(url.searchParams.get('w') ?? '');
  if (!room) return refuse('400 Bad Request');
  if (room.isFull) return refuse('503 Service Unavailable');
  sockets.handleUpgrade(ask, socket, head, ws => welcome(ws, room, cameFrom(ask), url.searchParams.get('build')));
});

/* ---- Talking ---- */

function welcome(ws, room, place, build) {
  ws.on('error', () => {});
  if (build !== BUILD) return ws.close(OLD_BUILD, 'reload');

  Object.assign(ws, { place, isHere: true });
  const id = room.join((data, isSpare) => sendUnlessStuck(ws, data, isSpare));
  ws.on('pong', () => { ws.isHere = true; });
  ws.on('close', () => room.leave(id));
  listen(ws, room, id);
}

/** What is spare, such as how somebody stands, is left out when too much is being sent. */
function sendUnlessStuck(ws, data, isSpare) {
  if (ws.readyState !== ws.OPEN) return;
  if (ws.bufferedAmount > MOST_BYTES_WAITING) return ws.terminate();
  if (!maySend(data.length) && isSpare) return;
  ws.send(data);
}

function listen(ws, room, id) {
  const maySay = allowance(FROM_ONE);
  ws.on('message', (data, isPose) => {
    if (!maySay(data.length)) return ws.close(1008, 'too much');
    if (isPose) room.passOnPose(id, data);
    else room.hear(id, parsed(data));
  });
}

function parsed(data) {
  try { return JSON.parse(data); } catch { return null; }
}

/* ---- Keeping on, and stopping ---- */

function dropTheSilent() {
  for (const ws of sockets.clients) {
    if (!ws.isHere) { ws.terminate(); continue; }
    ws.isHere = false;
    ws.ping();
  }
}

/** The page cannot see a ping, so it goes by this to know that the line is alive. */
function tellTheTime() {
  for (const room of rooms.all.values()) if (room.walkers.size) room.tellTime();
}

const heartbeat = setInterval(() => { dropTheSilent(); tellTheTime(); }, HEARTBEAT);

function closeDown() {
  clearInterval(heartbeat);
  server.close();
  for (const ws of sockets.clients) ws.close(1012, 'back soon');
  setTimeout(() => process.exit(0), 2000).unref();
}

process.on('SIGTERM', closeDown);
server.listen(PORT, '0.0.0.0', () => console.log(`Walking on port ${server.address().port}`));
