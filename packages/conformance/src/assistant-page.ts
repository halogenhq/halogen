import { userStorageKey, type ConversationMessage, type MessageChunk, type ToolMessagePart } from '@halogenhq/core';
import { within } from '@testing-library/dom';
import { afterEach, beforeEach, vi } from 'vitest';
import { click, get, settle } from './harness';
import { member, panelPage } from './panel-page';
import type { Mount } from './scene';

export const conversationsUrl = '/admin/assistant/conversations';
export const at = '2026-12-17T08:00:00Z';
export const metadata = { conversationId: 'c1', createdAt: at };

export type Status = NonNullable<ConversationMessage['metadata']['status']>;

export const question = (text: string): ConversationMessage => ({
    id: 'm1',
    role: 'user',
    metadata,
    parts: [{ type: 'text', text }],
});
export const answer = (status: Status, ...parts: ConversationMessage['parts']): ConversationMessage => ({
    id: 'm2',
    role: 'assistant',
    metadata: { ...metadata, status },
    parts,
});
export const text = (words: string) => ({ type: 'text' as const, text: words, state: 'done' as const });
export const call = (part: Partial<ToolMessagePart> = {}): ToolMessagePart => ({
    type: 'dynamic-tool',
    toolCallId: 't1',
    toolName: 'list-records',
    input: {},
    state: 'output-available',
    output: { summary: 'Listed 2 posts' },
    ...part,
});
type Run = {
    method: string | undefined;
    url: string;
    body: unknown;
    write: (...chunks: MessageChunk[]) => Promise<void>;
    end: () => Promise<void>;
    refuse: (status: number, message: string, headers?: Record<string, string>) => Promise<void>;
};

// Registers the hooks that keep each request for a run's stream, which the browser's `fetch` reads as it comes, until a
// test writes its chunks.
function streams(): Run[] {
    const runs: Run[] = [];
    beforeEach(() => {
        runs.length = 0;
        vi.spyOn(globalThis, 'fetch').mockImplementation(
            (url, init) =>
                new Promise((resolve) => {
                    let stream!: ReadableStreamDefaultController<Uint8Array>;
                    const body = new ReadableStream<Uint8Array>({ start: (given) => void (stream = given) });
                    const response = new Response(body, { status: 200 });
                    runs.push({
                        method: init?.method,
                        url: String(url),
                        body: typeof init?.body === 'string' ? JSON.parse(init.body) : undefined,
                        async write(...chunks) {
                            resolve(response);
                            for (const chunk of chunks) {
                                stream.enqueue(new TextEncoder().encode(`data: ${JSON.stringify(chunk)}\n\n`));
                            }
                            await settle();
                        },
                        async end() {
                            resolve(response);
                            stream.close();
                            await settle();
                        },
                        async refuse(status, message, headers) {
                            resolve(new Response(JSON.stringify({ message }), { status, headers }));
                            await settle();
                        },
                    });
                }),
        );
    });
    afterEach(() => vi.mocked(globalThis.fetch).mockRestore());
    return runs;
}

// Registers the hooks of a page of the panel with the assistant beside it.
export function assistantPage(mount: Mount) {
    const page = panelPage(mount);
    const runs = streams();
    // Where the browser keeps the conversation that the user opened last.
    const kept = userStorageKey('assistant', { auth: { user: member } } as never, '/admin');
    type Shown = Parameters<typeof page.show>[1];

    const show = (shown: Shown = {}, over: object = {}) =>
        page.show({ assistant: { conversationsUrl, ...over } }, { user: member, ...shown });
    const box = () => get<HTMLTextAreaElement>('textbox', 'Message');
    // Opens it on a page, empty unless the browser keeps a conversation.
    const open = async (shown?: Shown, over?: object) => {
        await show(shown, over);
        await click(await get('button', 'Open the assistant'));
        return box();
    };
    return {
        ...page,
        runs,
        kept,
        show,
        box,
        open,
        // Opens it on the conversation that the browser keeps, which holds `messages`. `other` answers any other request.
        async reopen(
            messages: ConversationMessage[],
            shown?: Shown,
            over?: object,
            other: Parameters<typeof page.answers>[0] = () => ({ result: { total: 2 } }),
        ) {
            localStorage.setItem(kept, 'c1');
            const conversation = { id: 'c1', title: 'Which posts wait?', lastMessageAt: at };
            page.answers((request) =>
                request.url === `${conversationsUrl}/c1` ? { conversation, messages } : other(request),
            );
            await open(shown, over);
            return within(await get('region', 'Conversation'));
        },
    };
}
