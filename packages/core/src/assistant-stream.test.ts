// @vitest-environment jsdom
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { describe, expect, it, vi } from 'vitest';
import { createMessageReader, readChunks, requestStream } from './assistant-stream';
import type { ConversationMessage, MessageChunk, Proposal } from './contract.gen';
import { iconNode } from './icon-nodes';

const metadata = { conversationId: 'c1', createdAt: '2026-12-17T08:00:00Z', status: 'running' as const };
const done = { ...metadata, status: 'completed' as const };
const proposal = {
    label: 'Publish',
    summary: 'Publish “Rust in production”',
    expiresAt: '2026-12-17T09:00:00Z',
    records: [{ title: 'Rust in production' }],
};

// A run that lists, then asks before it publishes, and is answered, as a stream replays it.
const run: MessageChunk[] = [
    { type: 'start', messageId: 'm1', messageMetadata: metadata },
    { type: 'start-step' },
    {
        type: 'tool-input-available',
        toolCallId: 't1',
        toolName: 'list-records',
        input: { resource: 'posts' },
        dynamic: true,
        title: 'List the posts',
    },
    { type: 'tool-output-available', toolCallId: 't1', output: { summary: 'Listed 2 posts' } },
    { type: 'finish-step' },
    { type: 'start-step' },
    { type: 'text-start', id: 'x1' },
    { type: 'text-delta', id: 'x1', delta: 'Two are ' },
    { type: 'text-delta', id: 'x1', delta: 'ready.' },
    { type: 'text-end', id: 'x1' },
    {
        type: 'tool-input-available',
        toolCallId: 't2',
        toolName: 'run-action',
        input: { action: 'publish' },
        dynamic: true,
    },
    { type: 'tool-approval-request', toolCallId: 't2', approvalId: 'a1', approvalDescriptor: proposal },
    { type: 'tool-approval-response', approvalId: 'a1', approved: true },
    { type: 'tool-output-available', toolCallId: 't2', output: { summary: 'Published 1 post' } },
    { type: 'finish-step' },
    { type: 'finish', messageMetadata: done },
];

const whole: ConversationMessage = {
    id: 'm1',
    role: 'assistant',
    metadata: done,
    parts: [
        { type: 'step-start' },
        {
            type: 'dynamic-tool',
            toolCallId: 't1',
            toolName: 'list-records',
            input: { resource: 'posts' },
            title: 'List the posts',
            state: 'output-available',
            output: { summary: 'Listed 2 posts' },
        },
        { type: 'step-start' },
        { type: 'text', text: 'Two are ready.', state: 'done' },
        {
            type: 'dynamic-tool',
            toolCallId: 't2',
            toolName: 'run-action',
            input: { action: 'publish' },
            state: 'output-available',
            approval: { id: 'a1', descriptor: proposal, approved: true },
            output: { summary: 'Published 1 post' },
        },
    ],
};

function build(chunks: MessageChunk[]) {
    const reader = createMessageReader();
    chunks.forEach(reader.read);
    return reader;
}

// A stream cut after each chunk and then followed: the second stream replays the message from the start.
function cutAndFollowed(chunks: MessageChunk[], message: ConversationMessage) {
    for (let cut = 1; cut <= chunks.length; cut += 1) {
        const reader = build(chunks.slice(0, cut));
        chunks.forEach(reader.read);
        expect(reader.message(), `cut after chunk ${cut}`).toEqual(message);
    }
}

describe('createMessageReader', () => {
    it('builds the message that the chunks describe, and the same one from a stream that was cut and followed', () => {
        const reader = build(run);
        expect(reader.message()).toEqual(whole);
        expect(reader.finished()).toBe(true);
        cutAndFollowed(run, whole);
    });

    it('keeps the drawings of the icons that a proposal names', () => {
        const iconNodes = { megaphone: [['path', { d: 'm3 11 18-5v12L3 14v-3z' }]] } satisfies Proposal['iconNodes'];
        const [open, call] = [run[0], run[10]];
        const asks = { toolCallId: 't2', approvalId: 'a1', approvalDescriptor: { ...proposal, iconNodes } };
        build([open, call, { type: 'tool-approval-request', ...asks }]);
        expect(iconNode('megaphone')).toEqual(iconNodes.megaphone);
    });

    it('holds the wait for the provider until the stream goes on, and keeps none of it in the message', () => {
        const reader = build(run.slice(0, 1));
        const before = reader.message();
        reader.read({ type: 'data-wait', data: { seconds: 58 }, transient: true });
        expect(reader.waiting()).toBe(58);
        expect(reader.message()).toBe(before);
        reader.read(run[1]);
        expect(reader.waiting()).toBeUndefined();
    });

    it('builds a new message object for each chunk that changes it', () => {
        const reader = build(run.slice(0, 8));
        const before = reader.message();
        reader.read(run[8]);
        expect(reader.message()).not.toBe(before);
        expect(before?.parts[3]).toEqual({ type: 'text', text: 'Two are ', state: 'streaming' });
    });

    it('marks a call that failed, that the user declined, and a run that failed or that the user stopped', () => {
        const reader = build([
            ...run.slice(0, 3),
            { type: 'tool-output-error', toolCallId: 't1', errorText: 'Posts are closed to you.' },
            ...run.slice(10, 12),
            { type: 'tool-approval-response', approvalId: 'a1', approved: false, reason: 'Not yet' },
            { type: 'tool-output-denied', toolCallId: 't2' },
            { type: 'error', errorText: 'The assistant isn’t available.' },
            { type: 'abort' },
        ]);
        expect(reader.message()?.parts.map((part) => part.type === 'dynamic-tool' && part.state)).toEqual([
            false,
            'output-error',
            'output-denied',
        ]);
        expect(reader.message()?.parts[2]).toMatchObject({ approval: { approved: false, reason: 'Not yet' } });
        expect(reader.error()).toBe('The assistant isn’t available.');
        expect(reader.aborted()).toBe(true);
        expect(reader.finished()).toBe(false);
    });

    it('refuses a chunk that the wire lacks, one before `start`, and a text or a call that it never began', () => {
        expect(() => build([run[0], { type: 'reasoning-start', id: 'r1' } as never])).toThrow(/lacks/);
        expect(() => build([run[1]])).toThrow(/begins with `start`/);
        expect(() => build([run[0], run[7]])).toThrow(/didn't start/);
        expect(() => build([run[0], run[3]])).toThrow(/didn't make/);
    });
});

// The neutral fixtures, which both backends write and every renderer reads.
const fixtures = new URL('../../../conformance/assistant/streams/', import.meta.url);
const files = existsSync(fixtures)
    ? readdirSync(fixtures).filter((name) => name.endsWith('.json') && name !== 'case.schema.json')
    : [];

describe.runIf(files.length > 0)('conformance/assistant/streams', () => {
    it.each(files)('%s builds its message, whole and cut after each chunk then followed', (name) => {
        const { chunks, message } = JSON.parse(readFileSync(new URL(name, fixtures), 'utf8')) as {
            chunks: MessageChunk[];
            message: ConversationMessage;
        };
        expect(build(chunks).message()).toEqual(message);
        cutAndFollowed(chunks, message);
    });
});

const sse = (...events: string[]) =>
    new Response(events.join(''), { headers: { 'content-type': 'text/event-stream' } });

describe('readChunks', () => {
    it("reads each event's chunk to `[DONE]`, whatever the network cuts its bytes into", async () => {
        const text = `data: ${JSON.stringify(run[0])}\n\n: a comment\n\ndata: ${JSON.stringify(run[1])}\n\ndata: [DONE]\n\ndata: {}\n\n`;
        const bytes = new TextEncoder().encode(text);
        const body = new ReadableStream<Uint8Array>({
            start(controller) {
                for (let at = 0; at < bytes.length; at += 7) controller.enqueue(bytes.slice(at, at + 7));
                controller.close();
            },
        });
        const read = vi.fn();
        await readChunks(new Response(body), read);
        expect(read.mock.calls.map(([chunk]) => chunk.type)).toEqual(['start', 'start-step']);
    });

    it('reads nothing of a run that no longer goes on', async () => {
        const read = vi.fn();
        await readChunks(new Response(null, { status: 204 }), read);
        expect(read).not.toHaveBeenCalled();
    });
});

describe('requestStream', () => {
    it("sends the panel's CSRF token and the JSON body, and throws the panel's error for a refusal", async () => {
        document.cookie = 'XSRF-TOKEN=a%3Db';
        const fetch = vi.spyOn(globalThis, 'fetch').mockResolvedValueOnce(sse('data: [DONE]\n\n'));
        await requestStream('post', '/admin/assistant/conversations', { data: { text: 'Hi' } });
        const [url, init] = fetch.mock.lastCall!;
        expect(url).toBe('/admin/assistant/conversations');
        expect(init).toMatchObject({ method: 'POST', credentials: 'same-origin', body: '{"text":"Hi"}' });
        expect(init?.headers).toMatchObject({ 'X-XSRF-TOKEN': 'a=b', Accept: 'text/event-stream' });

        const busy = { message: 'A run of this conversation goes on.' };
        fetch.mockResolvedValueOnce(
            new Response(JSON.stringify(busy), { status: 409, headers: { 'retry-after': '5' } }),
        );
        const refused = await requestStream('post', '/x').catch((error: unknown) => error);
        expect(refused).toMatchObject({ response: { status: 409, data: JSON.stringify(busy) } });
        fetch.mockRestore();
    });
});
