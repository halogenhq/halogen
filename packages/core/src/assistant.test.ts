// @vitest-environment jsdom
import { http, HttpResponseError, router, type HttpRequestConfig, type Page } from '@inertiajs/core';
import { afterEach, beforeEach, describe, expect, it, vi, type MockInstance } from 'vitest';
import {
    argumentRows,
    createConversation,
    deleteConversation,
    listConversations,
    MESSAGE_LIMIT,
    renameConversation,
    stepLine,
    toolCall,
    undoTimeLeft,
    namesItsRecord,
} from './assistant';
import { conversationUrl } from './assistant-history';
import type { ConversationMessage, Flash, MessageChunk } from './contract.gen';
import type { Translator } from './i18n';
import { iconNode } from './icon-nodes';
import { RECORD_PROPS } from './record-props';
import { endSession } from './session-ended';

vi.mock('./session-ended', () => ({ endSession: vi.fn() }));

const metadata = (status: 'running' | 'completed' | 'awaitingApproval') => ({
    conversationId: 'c1',
    createdAt: '2026-12-17T08:00:00Z',
    status,
});
const proposal = { label: 'Publish', summary: 'Publish', expiresAt: '2026-12-17T09:00:00Z', records: [] };

const stream = (...chunks: MessageChunk[]) =>
    new Response([...chunks.map((chunk) => `data: ${JSON.stringify(chunk)}\n\n`), 'data: [DONE]\n\n'].join(''));

const answered = (text: string): MessageChunk[] => [
    { type: 'start', messageId: 'm1', messageMetadata: metadata('running') },
    { type: 'start-step' },
    { type: 'text-start', id: 'x' },
    { type: 'text-delta', id: 'x', delta: text },
    { type: 'text-end', id: 'x' },
    { type: 'finish', messageMetadata: metadata('completed') },
];

const t = ((key: string) => key) as unknown as Translator;
// Each test's own spy, which nothing answers but what the test queues.
let fetch: MockInstance<typeof globalThis.fetch>;
const asked = () => fetch.mock.calls.map(([url, init]) => `${init?.method} ${String(url)}`);

function session() {
    const onOpened = vi.fn();
    const onGone = vi.fn();
    const conversation = createConversation({
        conversationsUrl: '/admin/assistant/conversations',
        t,
        onOpened,
        onGone,
    });
    return { conversation, onOpened, onGone };
}

beforeEach(() => {
    fetch = vi.spyOn(globalThis, 'fetch').mockRejectedValue(new Error('No answer was queued.'));
});
afterEach(() => vi.restoreAllMocks());

describe('a step that the user undid', () => {
    const run = (restored: number, kept: number, refused: number) => ({ restored, kept, refused });
    const words = ((key: string, params: object) => `${key} ${JSON.stringify(params)}`) as unknown as Translator;

    it('says how much of its run was put back', () => {
        expect(stepLine(words, 'Ran Approve', undefined)).toBe('Ran Approve');
        expect(stepLine(words, 'Ran Approve', run(5, 0, 0))).toBe('assistant.undone.all {"step":"Ran Approve"}');
        expect(stepLine(words, 'Ran Approve', run(3, 1, 1))).toBe(
            'assistant.undone.some {"step":"Ran Approve","restored":3,"count":5}',
        );
        expect(stepLine(words, 'Ran Approve', run(0, 5, 0))).toBe('assistant.undone.none {"step":"Ran Approve"}');
    });

    it('offers its Undo until its time passes', () => {
        const undo = { action: 'undo', expiresAt: '2026-12-17T08:10:00Z' };
        const at = (time: string) => Date.parse(time);
        expect(undoTimeLeft(undo, at('2026-12-17T08:09:00Z'))).toBe(60_000);
        expect(undoTimeLeft(undo, at('2026-12-17T08:10:00Z'))).toBe(0);
    });

    it("marks the call that a visit's flash names, through the stream's replay, and drops it with its conversation", async () => {
        let flashed: (flash: Flash) => void = () => {};
        const unlisten = vi.fn();
        vi.spyOn(router, 'on').mockImplementation(((_: string, listen: (event: unknown) => void) => {
            flashed = (flash) => listen({ detail: { flash } });
            return unlisten;
        }) as never);
        vi.spyOn(router, 'reload').mockImplementation(() => {});
        const { conversation } = session();
        const stop = conversation.start();
        const ran: MessageChunk[] = [
            { type: 'start', messageId: 'm1', messageMetadata: metadata('running') },
            { type: 'tool-input-available', toolCallId: 't1', toolName: 'run-action', input: {}, dynamic: true },
            { type: 'tool-output-available', toolCallId: 't1', output: { summary: 'Ran Approve' } },
            { type: 'finish', messageMetadata: metadata('completed') },
        ];
        const output = () => {
            const part = conversation.getSnapshot().messages.at(-1)!.parts.at(-1)!;
            return part.type === 'dynamic-tool' ? part.output : undefined;
        };
        fetch.mockResolvedValueOnce(stream(...ran));
        await conversation.send('Approve them');
        flashed({ undone: { conversationId: 'another', toolCallId: 't1', undone: run(1, 0, 0) } });
        flashed({});
        expect(output()).toEqual({ summary: 'Ran Approve' });
        flashed({ undone: { conversationId: 'c1', toolCallId: 't1', undone: run(1, 0, 0) } });
        expect(output()).toEqual({ summary: 'Ran Approve', undone: run(1, 0, 0) });
        fetch.mockResolvedValueOnce(stream(...ran));
        await conversation.follow();
        expect(output()).toEqual({ summary: 'Ran Approve', undone: run(1, 0, 0) });

        // A loaded conversation says itself what was undone.
        const stored = structuredClone(conversation.getSnapshot().messages.at(-1)!) as ConversationMessage;
        vi.spyOn(http.getClient(), 'request').mockResolvedValue({
            status: 200,
            headers: {},
            data: JSON.stringify({ conversation: { id: 'c1', title: 'A', lastMessageAt: '' }, messages: [stored] }),
        } as never);
        await conversation.open('c1');
        fetch.mockResolvedValueOnce(stream(...ran));
        await conversation.follow();
        expect(output()).toEqual({ summary: 'Ran Approve', undone: run(1, 0, 0) });
        conversation.clear();
        fetch.mockResolvedValueOnce(stream(...ran));
        await conversation.send('Approve them');
        expect(output()).toEqual({ summary: 'Ran Approve' });
        stop();
        expect(unlisten).toHaveBeenCalledOnce();
    });
});

describe('createConversation', () => {
    it('opens a conversation with a first message, and goes on with the next under it', async () => {
        const { conversation, onOpened } = session();
        fetch.mockResolvedValueOnce(stream(...answered('Two posts wait.')));
        await conversation.send('What waits for review?', [{ type: 'list', resource: 'posts', query: 'tab=review' }]);
        const { messages, conversation: opened, reading } = conversation.getSnapshot();
        expect(opened).toEqual({ id: 'c1', title: 'What waits for review?', lastMessageAt: '2026-12-17T08:00:00Z' });
        expect(onOpened).toHaveBeenCalledExactlyOnceWith(opened);
        expect(messages.map(({ role }) => role)).toEqual(['user', 'assistant']);
        expect(messages[1].parts.at(-1)).toEqual({ type: 'text', text: 'Two posts wait.', state: 'done' });
        expect(reading).toBe(false);
        expect(JSON.parse(String(fetch.mock.calls[0][1]?.body))).toEqual({
            text: 'What waits for review?',
            context: [{ type: 'list', resource: 'posts', query: 'tab=review' }],
        });

        fetch.mockResolvedValueOnce(
            stream(
                ...answered('Done').map((chunk) => (chunk.type === 'start' ? { ...chunk, messageId: 'm2' } : chunk)),
            ),
        );
        await conversation.send('Thanks');
        expect(asked()).toEqual([
            'POST /admin/assistant/conversations',
            'POST /admin/assistant/conversations/c1/messages',
        ]);
        expect(conversation.getSnapshot().messages).toHaveLength(4);
        expect(onOpened).toHaveBeenCalledOnce();
        expect(MESSAGE_LIMIT).toBe(10_000);
    });

    it("shows an answer at once, the stream's replay in place of the message, and what the write changed", async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        const { conversation } = session();
        const input = { resource: 'posts', action: 'publish-selected' };
        const waiting: MessageChunk[] = [
            { type: 'start', messageId: 'm1', messageMetadata: metadata('running') },
            { type: 'tool-input-available', toolCallId: 't1', toolName: 'run-action', input, dynamic: true },
            { type: 'tool-approval-request', toolCallId: 't1', approvalId: 'a1', approvalDescriptor: proposal },
            { type: 'finish', messageMetadata: metadata('awaitingApproval') },
        ];
        fetch.mockResolvedValueOnce(stream(...waiting));
        await conversation.send('Publish the ready ones');
        expect(reload).not.toHaveBeenCalled();
        let answer: (response: Response) => void = () => {};
        fetch.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
        const answering = conversation.answer([{ id: 'a1', approved: true }]);
        const shown = () => conversation.getSnapshot().messages.at(-1)!.parts.at(-1);
        expect(shown()).toMatchObject({ state: 'approval-responded', approval: { id: 'a1', approved: true } });
        answer(
            stream(
                ...waiting.slice(0, 3),
                { type: 'tool-approval-response', approvalId: 'a1', approved: true },
                { type: 'tool-output-available', toolCallId: 't1', output: { summary: 'Published 2 posts' } },
                { type: 'finish', messageMetadata: metadata('completed') },
            ),
        );
        await answering;
        expect(asked().at(-1)).toBe('POST /admin/assistant/conversations/c1/approvals');
        expect(conversation.getSnapshot().messages).toHaveLength(2);
        expect(shown()).toMatchObject({ state: 'output-available', output: { summary: 'Published 2 posts' } });
        await vi.waitFor(() =>
            expect(reload).toHaveBeenCalledExactlyOnceWith({
                except: ['record', ...RECORD_PROPS],
                invalidateCacheTags: ['halogen:posts'],
                preserveErrors: true,
                onSuccess: expect.any(Function),
            }),
        );
        // A list's rows come again in a reload that resets them, since one that scrolls infinitely would merge them.
        const { onSuccess } = reload.mock.lastCall![0]!;
        onSuccess!({ props: { tabCounts: { pending: 1 } } } as unknown as Page);
        expect(reload).toHaveBeenCalledOnce();
        onSuccess!({ props: { records: [], tabCounts: { pending: 1 } } } as unknown as Page);
        expect(reload).toHaveBeenLastCalledWith({ only: RECORD_PROPS, reset: RECORD_PROPS, preserveErrors: true });
        reload.mockClear();

        // The run's replay repeats an output that the page shows already.
        fetch.mockResolvedValueOnce(
            stream(...waiting.slice(0, 2), {
                type: 'tool-output-available',
                toolCallId: 't1',
                output: { summary: 'Published 2 posts' },
            }),
        );
        await conversation.follow();
        expect(reload).not.toHaveBeenCalled();
    });

    it('opens a conversation and follows the run that goes on, again as the network comes back', async () => {
        const { conversation } = session();
        const messages = { conversation: { id: 'c1', title: 'Hi', lastMessageAt: '' }, messages: [] as unknown[] };
        const iconNodes = { megaphone: [['path', { d: 'm3 11 18-5v12L3 14v-3z' }]] };
        const call = { type: 'dynamic-tool', toolCallId: 't1', toolName: 'run-action', input: {} };
        const approval = { id: 'a1', descriptor: { ...proposal, iconNodes } };
        const parts = [{ ...call, state: 'approval-requested', approval }];
        const running = { id: 'm1', role: 'assistant', metadata: metadata('running'), parts };
        vi.spyOn(http, 'getClient').mockReturnValue({
            request: async () => ({
                status: 200,
                headers: {},
                data: JSON.stringify({ ...messages, messages: [running] }),
            }),
        } as unknown as ReturnType<typeof http.getClient>);
        fetch.mockResolvedValueOnce(new Response(null, { status: 204 }));
        await conversation.open('c1');
        expect(asked()).toEqual(['GET /admin/assistant/conversations/c1/run']);
        expect(iconNode('megaphone')).toEqual(iconNodes.megaphone);

        const stop = conversation.start();
        fetch.mockResolvedValueOnce(stream(...answered('Back.')));
        window.dispatchEvent(new Event('online'));
        await vi.waitFor(() => expect(conversation.getSnapshot().messages[0].metadata.status).toBe('completed'));
        expect(asked()).toHaveLength(2);
        window.dispatchEvent(new Event('online'));
        expect(asked(), 'a run that ended is followed no more').toHaveLength(2);
        stop();
    });

    it('shows the conversation that the user opened last, and sends a message once it has opened', async () => {
        const { conversation } = session();
        const answers = new Map<string, (answer: unknown) => void>();
        vi.spyOn(http.getClient(), 'request').mockImplementation(
            ({ url }) => new Promise((resolve) => answers.set(url.slice(-2), resolve as never)),
        );
        const answer = (id: string) =>
            answers.get(id)!({
                status: 200,
                headers: {},
                data: JSON.stringify({ conversation: { id, title: id, lastMessageAt: '' }, messages: [] }),
            });
        const slow = conversation.open('c1');
        const opened = conversation.open('c2');
        fetch.mockResolvedValueOnce(stream(...answered('Here.')));
        const said = conversation.send('Go on');
        answer('c2');
        await opened;
        answer('c1');
        await Promise.all([slow, said]);
        expect(conversation.getSnapshot().conversation!.id).toBe('c2');
        expect(asked()).toEqual(['POST /admin/assistant/conversations/c2/messages']);

        const late = conversation.open('c1');
        conversation.clear();
        answer('c1');
        await late;
        expect(conversation.getSnapshot()).toMatchObject({ conversation: undefined, messages: [] });
    });

    it('says that a conversation was deleted meanwhile, and forgets it', async () => {
        const { conversation, onGone } = session();
        vi.spyOn(http.getClient(), 'request').mockRejectedValue(
            new HttpResponseError('Not found', { status: 404, headers: {}, data: '{"message":"Not Found"}' }),
        );
        await conversation.open('c1');
        expect(conversation.getSnapshot().failure).toEqual({ status: 404, message: 'assistant.history.gone' });
        expect(onGone).toHaveBeenCalledOnce();

        fetch.mockResolvedValueOnce(new Response('{}', { status: 404 }));
        await conversation.send('Hi');
        expect(onGone, 'a new conversation has none to forget').toHaveBeenCalledOnce();
    });

    it('says what a refused message failed with, and when to come back, and lets an ended session through', async () => {
        const { conversation } = session();
        const limited = { message: 'You have sent 10 messages in a minute.' };
        fetch.mockResolvedValueOnce(
            new Response(JSON.stringify(limited), { status: 429, headers: { 'retry-after': '42' } }),
        );
        await conversation.send('Hi');
        expect(conversation.getSnapshot().failure).toEqual({ status: 429, message: limited.message, retryAfter: 42 });

        fetch.mockResolvedValueOnce(new Response('{}', { status: 401 }));
        await conversation.send('Hi');
        expect(endSession).toHaveBeenCalledOnce();
    });
});

describe("a user's conversations", () => {
    it('are listed a page at a time, renamed, deleted and read call by call, under the panel', async () => {
        const request = vi.fn<(config: HttpRequestConfig) => Promise<unknown>>(async () => ({
            status: 200,
            headers: {},
            data: '{}',
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const url = '/admin/assistant/conversations';
        await listConversations(url, 'next');
        await renameConversation(url, 'c/1', 'Review desk');
        await deleteConversation(url, 'c1');
        await toolCall(url, 'c1', 't 1');
        expect(request.mock.calls.map(([config]) => [config.method, config.url, config.params ?? config.data])).toEqual(
            [
                ['get', url, { cursor: 'next' }],
                ['patch', `${url}/c%2F1`, { title: 'Review desk' }],
                ['delete', `${url}/c1`, undefined],
                ['get', `${url}/c1/calls/t%201`, undefined],
            ],
        );
        expect(conversationUrl(url, 'c1')).toBe(`${url}/c1`);
    });
});

describe("a call's arguments", () => {
    it('read as rows, each named by its path, with a list of plain values in one', () => {
        const input = {
            title: 'Publishing this quarter',
            parts: [
                { type: 'chart', filters: { published: true }, last: 12, columns: ['title', 'stage'] },
                { type: 'text', text: '', filters: {}, sort: null, keys: [] },
            ],
        };
        expect(argumentRows(input)).toEqual([
            { name: 'title', value: 'Publishing this quarter' },
            { name: 'parts[0].type', value: 'chart' },
            { name: 'parts[0].filters.published', value: 'true' },
            { name: 'parts[0].last', value: '12' },
            { name: 'parts[0].columns', value: 'title, stage' },
            { name: 'parts[1].type', value: 'text' },
            { name: 'parts[1].text', value: '' },
            { name: 'parts[1].filters', value: '{}' },
            { name: 'parts[1].sort', value: '' },
            { name: 'parts[1].keys', value: '[]' },
        ]);
        expect(argumentRows({})).toEqual([]);
        expect(argumentRows('a')).toEqual([]);
    });
});

it('tells a proposal whose summary names its one record', () => {
    const one = { records: [{}], count: 1 } as unknown as Parameters<typeof namesItsRecord>[0];
    expect(namesItsRecord(one)).toBe(true);
    expect(namesItsRecord({ ...one, count: undefined })).toBe(true);
    expect(namesItsRecord({ ...one, count: 3 })).toBe(false);
    expect(namesItsRecord({ ...one, records: [] })).toBe(false);
});
