import { HttpResponseError } from '@inertiajs/core';
import { EventSourceParserStream } from 'eventsource-parser/stream';
import type { ConversationMessage, ConversationPart, MessageChunk, ToolMessagePart } from './contract.gen';
import { keepIconNodes } from './icon-nodes';

type MessageReader = {
    // Takes the next chunk of a run's stream. Throws on one that the wire doesn't have, or that names a text or a call
    // that the message lacks.
    read: (chunk: MessageChunk) => void;
    // The message as the chunks have built it, a new object after each chunk that changes it.
    message: () => ConversationMessage | undefined;
    // What the run failed with, for the user.
    error: () => string | undefined;
    // Whether the user stopped the run.
    aborted: () => boolean;
    // The seconds that the run waits for its provider, as on a rate limit, until the stream goes on.
    waiting: () => number | undefined;
    finished: () => boolean;
};

// Builds a message of the assistant from its stream, in the AI SDK's UI message stream protocol. Every stream replays
// its message from the start, as a stream that follows a run, or answers its proposals, does: `start` begins it again.
export function createMessageReader(): MessageReader {
    let message: ConversationMessage | undefined;
    // Each text's part, by the text's ID.
    let texts = new Map<string, number>();
    let error: string | undefined;
    let aborted = false;
    let finished = false;
    let waiting: number | undefined;

    const started = (): ConversationMessage => {
        if (!message) throw new Error('A stream begins with `start`.');
        return message;
    };
    const change = (at: number, part: ConversationPart) => {
        const current = started();
        message = { ...current, parts: current.parts.map((each, index) => (index === at ? part : each)) };
    };
    const add = (part: ConversationPart) => {
        const current = started();
        message = { ...current, parts: [...current.parts, part] };
    };
    const text = (id: string) => {
        const at = texts.get(id);
        if (at === undefined) throw new Error(`The stream names a text that it didn't start: ${id}.`);
        return at;
    };
    const call = (matches: (part: ToolMessagePart) => boolean, named: string) => {
        const at = started().parts.findIndex((part) => part.type === 'dynamic-tool' && matches(part));
        if (at < 0) throw new Error(`The stream names a call that it didn't make: ${named}.`);
        return { at, part: started().parts[at] as ToolMessagePart };
    };
    const callOf = (toolCallId: string) => call((part) => part.toolCallId === toolCallId, toolCallId);

    const read = (chunk: MessageChunk) => {
        if (chunk.type === 'data-wait') {
            waiting = chunk.data.seconds;
            return;
        }
        waiting = undefined;
        switch (chunk.type) {
            case 'start':
                message = { id: chunk.messageId, role: 'assistant', metadata: chunk.messageMetadata, parts: [] };
                texts = new Map();
                error = undefined;
                aborted = false;
                finished = false;
                return;
            case 'start-step':
                return add({ type: 'step-start' });
            case 'text-start':
                texts.set(chunk.id, started().parts.length);
                return add({ type: 'text', text: '', state: 'streaming' });
            case 'text-delta': {
                const at = text(chunk.id);
                const part = started().parts[at] as Extract<ConversationPart, { type: 'text' }>;
                return change(at, { ...part, text: part.text + chunk.delta });
            }
            case 'text-end': {
                const at = text(chunk.id);
                return change(at, { ...started().parts[at], state: 'done' } as ConversationPart);
            }
            case 'tool-input-available':
                return add({
                    type: 'dynamic-tool',
                    toolCallId: chunk.toolCallId,
                    toolName: chunk.toolName,
                    input: chunk.input,
                    state: 'input-available',
                    ...(chunk.title !== undefined && { title: chunk.title }),
                });
            case 'tool-approval-request': {
                keepIconNodes(chunk.approvalDescriptor);
                const { at, part } = callOf(chunk.toolCallId);
                const approval = { id: chunk.approvalId, descriptor: chunk.approvalDescriptor };
                return change(at, { ...part, state: 'approval-requested', approval });
            }
            case 'tool-approval-response': {
                const { at, part } = call((part) => part.approval?.id === chunk.approvalId, chunk.approvalId);
                const { approved, reason } = chunk;
                const approval = { ...part.approval!, approved, ...(reason !== undefined && { reason }) };
                return change(at, { ...part, state: 'approval-responded', approval });
            }
            case 'tool-output-available': {
                const { at, part } = callOf(chunk.toolCallId);
                return change(at, { ...part, state: 'output-available', output: chunk.output });
            }
            case 'tool-output-error': {
                const { at, part } = callOf(chunk.toolCallId);
                return change(at, { ...part, state: 'output-error', errorText: chunk.errorText });
            }
            case 'tool-output-denied': {
                const { at, part } = callOf(chunk.toolCallId);
                return change(at, { ...part, state: 'output-denied' });
            }
            case 'message-metadata':
                message = { ...started(), metadata: chunk.messageMetadata };
                return;
            case 'finish-step':
                started();
                return;
            case 'error':
                started();
                error = chunk.errorText;
                return;
            case 'abort':
                started();
                aborted = true;
                return;
            case 'finish':
                message = { ...started(), metadata: chunk.messageMetadata };
                finished = true;
                return;
            default:
                throw new Error(
                    `The stream sent a chunk that the assistant's protocol lacks: ${JSON.stringify(chunk)}.`,
                );
        }
    };

    return {
        read,
        message: () => message,
        error: () => error,
        aborted: () => aborted,
        finished: () => finished,
        waiting: () => waiting,
    };
}

// Reads the stream of a response to its end, `data: [DONE]`, and hands each chunk to `read`. A response that isn't a
// stream, as a `204` when nothing runs, reads nothing.
export async function readChunks(response: Response, read: (chunk: MessageChunk) => void): Promise<void> {
    if (!response.body || response.status === 204) return;
    const events = response.body.pipeThrough(new TextDecoderStream()).pipeThrough(new EventSourceParserStream());
    const reader = events.getReader();
    try {
        for (;;) {
            const { done, value } = await reader.read();
            if (done || value.data === '[DONE]') return;
            read(JSON.parse(value.data) as MessageChunk);
        }
    } finally {
        reader.releaseLock();
    }
}

// A request whose answer is a stream, with the panel's session and CSRF token, as Inertia's client sends them, which
// reads its answer whole. A failure throws the `HttpResponseError` that the panel's other requests do.
export async function requestStream(
    method: 'get' | 'post' | 'delete',
    url: string,
    { data, signal }: { data?: unknown; signal?: AbortSignal } = {},
): Promise<Response> {
    const token = /(?:^|;\s*)XSRF-TOKEN=([^;]*)/.exec(document.cookie)?.[1];
    const response = await fetch(url, {
        method: method.toUpperCase(),
        credentials: 'same-origin',
        signal,
        headers: {
            Accept: 'text/event-stream',
            'X-Requested-With': 'XMLHttpRequest',
            ...(data !== undefined && { 'Content-Type': 'application/json' }),
            ...(token && { 'X-XSRF-TOKEN': decodeURIComponent(token) }),
        },
        body: data === undefined ? undefined : JSON.stringify(data),
    });
    if (response.ok) return response;
    const headers = Object.fromEntries(response.headers);
    throw new HttpResponseError(
        response.statusText,
        { status: response.status, data: await response.text(), headers },
        url,
    );
}
