// The page. All of it is read once, and only what was read can be asked for.
import { readFileSync, readdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { brotliCompressSync, gzipSync, constants } from 'node:zlib';
import { extname, join } from 'node:path';

const SITE = join(import.meta.dirname, '../site');
const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.webp': 'image/webp', '.mp3': 'audio/mpeg' };

const digest = (...parts) => parts.reduce((hash, part) => hash.update(part), createHash('sha1')).digest('base64url');

const files = readdirSync(SITE).filter(name => TYPES[extname(name)]).sort().map(name => ({ name, raw: readFileSync(join(SITE, name)) }));

/** Which build of the page this is: two different ones may not share a world. */
export const BUILD = digest(...files.map(f => f.raw)).slice(0, 10);

const sayWhatThisIs = html => Buffer.from(html.toString()
  .replace('<meta charset="utf-8">', `$&\n<meta name="company" content="${BUILD}">`)
  .replace('<meta name="commit" content="">', `<meta name="commit" content="${process.env.RENDER_GIT_COMMIT ?? ''}">`));

function prepared(name, raw) {
  const type = TYPES[extname(name)], tag = `"${digest(raw)}"`;
  const br = brotliCompressSync(raw, { params: { [constants.BROTLI_PARAM_QUALITY]: 5 } });
  return { type, tag, raw, br, gzip: gzipSync(raw) };
}

const pages = new Map(files.map(({ name, raw }) => ['/' + name, prepared(name, name === 'index.html' ? sayWhatThisIs(raw) : raw)]));
pages.set('/', pages.get('/index.html'));

export function servePage(ask, answer) {
  const path = ask.url.split('?')[0], page = pages.get(path);

  if (path === '/healthz') return answer.end('ok');
  if (!page) return answer.writeHead(404).end();
  if (!['GET', 'HEAD'].includes(ask.method)) return answer.writeHead(405).end();
  sendPage(page, ask, answer);
}

function sendPage(page, ask, answer) {
  const head = { 'content-type': page.type, 'cache-control': 'no-cache', etag: page.tag, vary: 'accept-encoding' };
  if (ask.headers['if-none-match']?.includes(page.tag)) return answer.writeHead(304, head).end();

  const encoding = ['br', 'gzip'].find(e => ask.headers['accept-encoding']?.includes(e)), body = page[encoding ?? 'raw'];
  if (encoding) head['content-encoding'] = encoding;
  answer.writeHead(200, { ...head, 'content-length': body.length }).end(ask.method === 'HEAD' ? undefined : body);
}
