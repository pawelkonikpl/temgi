// Smoke check of the presence socket (.github/task/presence.md). Needs Node 22+ (global WebSocket)
// and a running server with the dev Keycloak: node scripts/smoke-presence.mjs [http://localhost:3000]
// Signs in as the demo users ala and bartek with scripts/dev-token.sh (Bearer on the socket).
import { execFileSync } from 'node:child_process';

const base = process.argv[2] ?? 'http://localhost:3000';
const devToken = new URL('./dev-token.sh', import.meta.url).pathname;
const token = (user) => execFileSync(devToken, [user], { encoding: 'utf8' }).trim();
const tokens = { ala: token('ala'), bartek: token('bartek') };
const auth = (user) => ({ authorization: `Bearer ${tokens[user]}` });
const OLA = 'Ala Nowak';
const BARTEK = 'Bartek Wiśniewski';
const wsUrl = `${base.replace(/^http/, 'ws')}/presence/ws`;
let failed = 0;

function check(id, ok, detail) {
  if (!ok) failed++;
  console.log(`#${id} ${ok ? 'ok' : 'FAIL'} ${detail}`);
}

/** Opens a socket, sends `first` and collects messages; `next(type)` waits for one of that type. */
function client(first, user = 'ala') {
  const ws = new WebSocket(wsUrl, { headers: auth(user) });
  const inbox = [];
  const waiters = [];
  let closed = false;
  ws.onopen = () => ws.send(typeof first === 'string' ? first : JSON.stringify(first));
  ws.onmessage = (e) => { inbox.push(JSON.parse(e.data)); flush(); };
  ws.onclose = () => { closed = true; flush(); };
  function flush() {
    for (const w of [...waiters]) {
      const i = inbox.findIndex((m) => m.type === w.type);
      if (i >= 0) { waiters.splice(waiters.indexOf(w), 1); w.resolve(inbox.splice(i, 1)[0]); }
      else if (w.type === 'close' && closed) { waiters.splice(waiters.indexOf(w), 1); w.resolve({ type: 'close' }); }
    }
  }
  return {
    send: (m) => ws.send(typeof m === 'string' ? m : JSON.stringify(m)),
    close: () => ws.close(),
    get closed() { return closed; },
    inbox,
    next: (type, ms = 2000) => new Promise((resolve) => {
      waiters.push({ type, resolve });
      flush();
      setTimeout(() => resolve(null), ms);
    }),
  };
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const list = async () => (await fetch(`${base}/presence`, { headers: auth('ala') })).json();

// A `name` in hello is ignored: the user is whoever signed the socket.
const ola = client({ type: 'hello', name: 'Somebody else', status: 'online' });
const snap = await ola.next('snapshot');
check(1, snap?.users.some((u) => u.name === OLA && u.status === 'online'), JSON.stringify(snap));

const bartek = client({ type: 'hello', status: 'online' }, 'bartek');
await bartek.next('snapshot');
const joined = await ola.next('presence');
check(2, joined?.user.name === BARTEK && !!joined.user.id, JSON.stringify(joined));

bartek.send({ type: 'status', status: 'focus', text: 'Working on TEM-3' });
const focus = await ola.next('presence');
const echo = await bartek.next('presence');
check(3, focus?.user.status === 'focus' && focus.user.text === 'Working on TEM-3' && echo?.user.status === 'focus', JSON.stringify(focus));

const bartek2 = client({ type: 'hello', status: 'online' }, 'bartek');
await bartek2.next('snapshot');
const second = await ola.next('presence');
check('3b', second?.user.status === 'online', `latest connection wins: ${JSON.stringify(second)}`);
bartek2.send({ type: 'status', status: 'online', in_huddle: true });
const huddle = await ola.next('presence');
check(7, huddle?.user.status === 'huddle', JSON.stringify(huddle));
bartek2.close();
const back = await ola.next('presence');
check(6, back?.user.status === 'focus' && (await list()).some((u) => u.name === BARTEK), `one of two tabs closed: ${JSON.stringify(back)}`);

const ordered = await list();
check('order', ordered.map((u) => u.name).join(',') === `${OLA},${BARTEK}`, JSON.stringify(ordered.map((u) => [u.name, u.status])));

bartek.close();
const off = await ola.next('offline');
check(5, off?.name === BARTEK && off.id === joined?.user.id && !(await list()).some((u) => u.name === BARTEK), JSON.stringify(off));

const early = client({ type: 'status', status: 'online' });
const e12 = await early.next('error');
check(12, e12?.code === 'bad_request' && (await early.next('close')) !== null, JSON.stringify(e12));

for (const [label, hello] of [
  ['busy', { type: 'hello', status: 'busy' }],
  ['81 chars text', { type: 'hello', status: 'online', text: 'y'.repeat(81) }],
]) {
  const c = client(hello, 'bartek');
  const err = await c.next('error');
  check(`13 ${label}`, err?.code === 'validation' && (await c.next('close')) !== null, JSON.stringify(err));
}
check('13 silent', !ola.inbox.some((m) => m.type === 'presence'), 'nobody heard about rejected hellos');

const anon = new WebSocket(wsUrl);
const anonResult = await new Promise((resolve) => { anon.onopen = () => resolve('open'); anon.onerror = () => resolve('refused'); });
check('auth', anonResult === 'refused', `a socket without a token is refused: ${anonResult}`);

ola.send({ type: 'status', status: 'busy' });
const e14 = await ola.next('error');
await sleep(200);
check(14, e14?.code === 'validation' && !ola.closed && (await list())[0].status === 'online', JSON.stringify(e14));

ola.send(JSON.stringify({ type: 'status', status: 'away', text: 'z'.repeat(5000) }));
const e15 = await ola.next('error');
check(15, e15?.code === 'too_large' && (await list())[0].status === 'online', JSON.stringify(e15));

ola.send({ type: 'ping' });
check('ping', (await ola.next('pong')) !== null, 'pong');

ola.close();
await sleep(300);
check('empty', (await list()).length === 0, 'GET /presence is empty after the last close');

console.log(failed ? `${failed} failed` : 'all passed');
process.exit(failed ? 1 : 0);
