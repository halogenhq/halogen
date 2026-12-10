// The collaborative text's transport, measured (T61.1): the Yjs updates that TipTap's collaboration extension writes
// for a post's content, while typing, pasting a long article and on a first sync, and the messages each route would
// send them in, against Reverb's caps.
//
//     node benches/collaborative-text/measure.mjs
//
// Two editors share one post's content, each with its own Y.Doc, and every update of one reaches the other, as the
// transport would carry it. The editors run TipTap's StarterKit in jsdom, whose schema keeps the text of the post's
// table and FAQ but not their own nodes; the post is The Forge's longest seeded post, "A field guide to PostgreSQL 18",
// and the long article is a feature of at least 2,400 words built from the seed's own sentences.
// The report goes to stdout as Markdown, which `roadmap/research/collaborative-text-transport-2026-12-08.md` records.
import { readFileSync } from 'node:fs';
import { findPackageJSON } from 'node:module';
import { JSDOM } from 'jsdom';

const dom = new JSDOM('<!doctype html><html><body></body></html>', { pretendToBeVisual: true });
for (const name of ['window', 'document', 'navigator', 'Node', 'HTMLElement', 'DOMParser', 'getComputedStyle']) {
    Object.defineProperty(globalThis, name, { value: dom.window[name], configurable: true, writable: true });
}
globalThis.requestAnimationFrame = (callback) => setTimeout(callback, 0);

const Y = await import('yjs');
const { Editor } = await import('@tiptap/core');
const { default: StarterKit } = await import('@tiptap/starter-kit');
const { default: Collaboration } = await import('@tiptap/extension-collaboration');
const { Awareness, encodeAwarenessUpdate } = await import('y-protocols/awareness');

/** Reverb's caps, `REVERB_APP_MAX_MESSAGE_SIZE` and `REVERB_MAX_REQUEST_SIZE`, both 10,000 bytes by default. */
const MAX_MESSAGE = 10_000;
const MAX_REQUEST = 10_000;

/** The channel a post's content would sync on, at its longest key in the demo. */
const CHANNEL = 'private-halogen-collaboration.admin.posts.1000.content';

const SUBJECT = 'PostgreSQL 18';
const LONGEST_POST =
    `<p>Everything a working team needs to know about ${SUBJECT}, in one place.</p><h2>Where to start</h2>` +
    `<p>Begin with the smallest change that teaches you something about ${SUBJECT}.</p>` +
    '<h2>Benchmarks</h2><table><tbody>' +
    '<tr><th><p>Measure</p></th><th><p>Before</p></th><th><p>After</p></th></tr>' +
    '<tr><td><p>p50 latency</p></td><td><p>42 ms</p></td><td><p>18 ms</p></td></tr>' +
    '<tr><td><p>p99 latency</p></td><td><p>310 ms</p></td><td><p>95 ms</p></td></tr>' +
    '</tbody></table>' +
    `<h2>FAQ</h2><details><summary>Do we need ${SUBJECT} today?</summary><div data-type="detailsContent">` +
    '<p>Not before it solves a problem you have; the guide shows how to tell.</p></div></details>' +
    '<details><summary>Where do we start?</summary><div data-type="detailsContent">' +
    '<p>With one service and a measure of what it does today.</p></div></details>';

const SUBJECTS = [
    'Rust 1.92',
    'Laravel for Rust',
    'React 19',
    'PostgreSQL 18',
    'TypeScript 6',
    'WebAssembly components',
    'supply-chain security',
    'accessible forms',
    'property-based testing',
    'zero-downtime deploys',
];
const SENTENCES = [
    'What changes when {} meets a real codebase, and what doesn’t.',
    'Everything a working team needs to know about {}, in one place.',
    'Twelve months of {} in production, told by the people who ran it.',
    'The differences that matter in {}, and the ones you can skip.',
    'Why The Forge thinks {} deserves your next sprint.',
    'Begin with the smallest change that teaches you something about {}.',
    'Not before it solves a problem you have; the guide shows how to tell.',
    'With one service and a measure of what it does today.',
];

/** A long read: a section per subject, each a heading and paragraphs of the seed's sentences, to about 2,400 words. */
function longArticle() {
    let html = '';
    let words = 0;
    for (let section = 0; words < 2_400; section++) {
        const subject = SUBJECTS[section % SUBJECTS.length];
        html += `<h2>${section + 1}. ${subject}</h2>`;
        for (let paragraph = 0; paragraph < 4; paragraph++) {
            const text = Array.from({ length: 6 }, (_, at) =>
                SENTENCES[(section + paragraph + at) % SENTENCES.length].replace('{}', subject),
            ).join(' ');
            words += text.split(/\s+/).length;
            html += paragraph === 1 ? `<p><strong>${text}</strong></p>` : `<p>${text}</p>`;
        }
    }
    return { html, words };
}

/** Two editors on one document, whose updates each reach the other, with every update `a` writes recorded. */
function pair() {
    const docA = new Y.Doc();
    const docB = new Y.Doc();
    const sent = [];
    docA.on('update', (update, origin) => {
        if (origin === 'remote') return;
        sent.push(update);
        Y.applyUpdate(docB, update, 'remote');
    });
    docB.on('update', (update, origin) => {
        if (origin !== 'remote') Y.applyUpdate(docA, update, 'remote');
    });
    const editor = (doc) =>
        new Editor({
            element: document.createElement('div'),
            extensions: [StarterKit.configure({ undoRedo: false }), Collaboration.configure({ document: doc })],
        });
    return { docA, docB, a: editor(docA), b: editor(docB), sent };
}

const base64 = (bytes) => Buffer.from(bytes).toString('base64');

/** The client event that would carry `update` through Reverb alone: the WebSocket frame a browser sends. */
const whisperFrame = (update) =>
    Buffer.byteLength(JSON.stringify({ event: 'client-yjs-update', channel: CHANNEL, data: { update: base64(update) } }));

/** The sync route's request, `update` as the body's bytes. */
const syncRequest = (update) => update.byteLength;

/** The broadcast that the sync route would publish to the others, through Reverb's HTTP API. */
const broadcastRequest = (update) =>
    Buffer.byteLength(
        JSON.stringify({
            name: 'halogen.collaboration.update',
            channels: [CHANNEL],
            data: JSON.stringify({ update: base64(update), clientId: 1234567890 }),
            socket_id: '1234567890.1234567890',
        }),
    );

const stats = (sizes) => {
    const sorted = [...sizes].sort((x, y) => x - y);
    const at = (q) => sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))];
    return { count: sizes.length, min: sorted[0], p50: at(0.5), p99: at(0.99), max: sorted.at(-1) };
};

const rows = [];
const row = (scenario, update) =>
    rows.push({
        scenario,
        update: update.byteLength,
        whisper: whisperFrame(update),
        sync: syncRequest(update),
        broadcast: broadcastRequest(update),
    });

// The first sync: the post's content written into an empty document, which a browser that opens the post with no
// draft yet sends, and the state a browser fetches when it joins.
const post = pair();
post.a.commands.setContent(LONGEST_POST);
row('Longest post, initial content', post.sent.at(-1));
row('Longest post, state a joiner fetches', Y.encodeStateAsUpdate(post.docA));
const article = longArticle();
const feature = pair();
feature.a.commands.setContent(article.html);
row(`Long article (${article.words} words), initial content`, feature.sent.at(-1));
row('Long article, state a joiner fetches', Y.encodeStateAsUpdate(feature.docA));

// Pasting the long article at the end of the post.
post.sent.length = 0;
post.a.commands.focus('end');
post.a.commands.insertContent(article.html);
row('Pasting the long article into the post', post.sent.at(-1));

// Typing a paragraph into the post, one keystroke per transaction, as the editor writes them.
post.sent.length = 0;
const typed = 'Measure the plan before and after, and keep the numbers with the change. '.repeat(4);
post.a.commands.focus('end');
post.a.commands.splitBlock();
for (const char of typed) post.a.commands.insertContent(char);
const keystrokes = post.sent.slice(1);
const typing = stats(keystrokes.map((update) => update.byteLength));
const whispers = stats(keystrokes.map(whisperFrame));

// The same keystrokes merged in batches, as a provider that sends at most once per interval would send them, at 80
// words a minute, about 6.7 keystrokes a second.
const KEYSTROKES_PER_SECOND = (80 * 5) / 60;
const batches = [100, 250, 500, 1000].map((interval) => {
    const size = Math.max(1, Math.round((KEYSTROKES_PER_SECOND * interval) / 1000));
    const merged = [];
    for (let at = 0; at < keystrokes.length; at += size) merged.push(Y.mergeUpdates(keystrokes.slice(at, at + size)));
    const sizes = merged.map((update) => update.byteLength);
    return { interval, size, perSecond: KEYSTROKES_PER_SECOND / size, ...stats(sizes) };
});

// A caret: the awareness update with T38.3's member data and the cursor's relative positions.
const awareness = new Awareness(post.docA);
const anchor = Y.createRelativePositionFromTypeIndex(post.docA.getXmlFragment('default'), 3);
awareness.setLocalState({
    user: { id: 42, name: 'Minh Nguyen', avatarUrl: 'https://forge.example.com/storage/avatars/minh-nguyen.jpg' },
    cursor: { anchor: Y.relativePositionToJSON(anchor), head: Y.relativePositionToJSON(anchor) },
});
const caret = encodeAwarenessUpdate(awareness, [post.docA.clientID]);

// Both documents converged.
if (post.a.getHTML() !== post.b.getHTML() || feature.a.getHTML() !== feature.b.getHTML()) {
    throw new Error('the editors diverged');
}

const version = (name) => JSON.parse(readFileSync(findPackageJSON(name, import.meta.url), 'utf8')).version;
const flag = (bytes, cap) => (bytes > cap ? `**${bytes.toLocaleString('en')}**` : bytes.toLocaleString('en'));
const lines = [
    `Yjs ${version('yjs')}, TipTap ${version('@tiptap/core')}, ` +
        `Node ${process.version}. Bold: over Reverb's 10,000-byte cap.`,
    '',
    '| Scenario | Update | Client event frame | Sync request | Broadcast request |',
    '|---|--:|--:|--:|--:|',
    ...rows.map(
        (r) =>
            `| ${r.scenario} | ${r.update.toLocaleString('en')} | ${flag(r.whisper, MAX_MESSAGE)} | ` +
            `${r.sync.toLocaleString('en')} | ${flag(r.broadcast, MAX_REQUEST)} |`,
    ),
    '',
    `Typing ${keystrokes.length} keystrokes, one update each: update ${typing.min}–${typing.max} bytes ` +
        `(p50 ${typing.p50}, p99 ${typing.p99}); client event frame ${whispers.min}–${whispers.max} bytes.`,
    '',
    `At 80 words a minute (${KEYSTROKES_PER_SECOND.toFixed(1)} keystrokes a second), merged per interval:`,
    '',
    '| Interval (ms) | Keystrokes per message | Messages a second | Merged update p50 | Merged update max |',
    '|--:|--:|--:|--:|--:|',
    ...batches.map((b) => `| ${b.interval} | ${b.size} | ${b.perSecond.toFixed(1)} | ${b.p50} | ${b.max} |`),
    '',
    `A caret's awareness update: ${caret.byteLength} bytes; its client event frame: ` +
        `${Buffer.byteLength(JSON.stringify({ event: 'client-yjs-awareness', channel: CHANNEL, data: { update: base64(caret) } }))} bytes.`,
    '',
    `Document state after the paste and the typing: ${Y.encodeStateAsUpdate(post.docA).byteLength.toLocaleString('en')} bytes; ` +
        `its state vector: ${Y.encodeStateVector(post.docA).byteLength} bytes.`,
];
console.log(lines.join('\n'));
for (const editor of [post.a, post.b, feature.a, feature.b]) editor.destroy();
// jsdom's window keeps the event loop alive after the editors are gone.
process.exit();
