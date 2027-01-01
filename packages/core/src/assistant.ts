// `@halogenhq/core/assistant`: the panel's assistant, a conversation with it and what a page shares with a message,
// which a renderer draws. Only the assistant's own chunk loads it, but the page's offers, which the pages make as they
// show.
import { HttpResponseError, router } from '@inertiajs/core';
import { suggestEdits } from './assistant-context';
import { conversationUrl } from './assistant-history';
import { createMessageReader, readChunks, requestStream } from './assistant-stream';
import { resourceCacheTag } from './cache-tags';
import type {
    ApprovalsWrite,
    Conversation,
    ConversationMessage,
    ConversationMessages,
    ConversationMessageWrite,
    Flash,
    MessageStatus,
    Proposal,
    ToolCallRecord,
    ToolUndo,
    UndoneCall,
    UndoneRun,
} from './contract.gen';
import { describeError } from './errors';
import type { Translator } from './i18n';
import { keepIconNodes } from './icon-nodes';
import { isObject } from './json';
import { RECORD_PROPS } from './record-props';
import { endSession } from './session-ended';
import { afterWrites, errorMessage, isUnauthenticated, noteWrite, requestJson } from './writes';

export { blocksOf, showsProgress } from './assistant-blocks';
export {
    CONVERSATION_TITLE_LIMIT,
    createConversationList,
    deleteConversation,
    listConversations,
    renameConversation,
} from './assistant-history';

// The longest message that the server takes, in characters.
/** @internal */
export const MESSAGE_LIMIT = 10_000;

// The tools that write, each after the user's approval.
const WRITES = new Set(['create-record', 'update-record', 'delete-record', 'run-action']);

// The page shows what an approved write changed, as an action's own run does: its props again, such as a list's tab
// counts and the sidebar's badges, and no prefetched page of the resources that it wrote. An edit page's record stays,
// since the user may be typing in its form. A list that scrolls infinitely merges its rows on a partial reload, so they
// start again from its first page in place of the old, in a reload of their own: Inertia reloads only the props that a
// reload resets.
function showWrites(resources: Set<string | null>) {
    noteWrite();
    const invalidateCacheTags = [...resources].flatMap((slug) => (slug === null ? [] : [resourceCacheTag(slug)]));
    void afterWrites().then(() =>
        router.reload({
            except: ['record', ...RECORD_PROPS],
            invalidateCacheTags,
            preserveErrors: true,
            onSuccess: (page) => {
                if (RECORD_PROPS.some((prop) => prop in page.props))
                    router.reload({ only: RECORD_PROPS, reset: RECORD_PROPS, preserveErrors: true });
            },
        }),
    );
}

// What the provider received of a call, while the panel keeps it.
export function toolCall(conversationsUrl: string, id: string, call: string): Promise<ToolCallRecord> {
    const url = `${conversationUrl(conversationsUrl, id)}/calls/${encodeURIComponent(call)}`;
    return requestJson({ method: 'get', url });
}

type ArgumentRow = { name: string; value: string };

// A call's arguments as rows of a name and a value, which a step shows before their JSON. A nested value is named by its
// path, as the server names a fault, `parts[1].date`, and a list of plain values is one row.
/** @internal */
export function argumentRows(input: unknown): ArgumentRow[] {
    const rows: ArgumentRow[] = [];
    const add = (name: string, value: unknown) => {
        if (Array.isArray(value) && value.some((item) => typeof item === 'object' && item !== null)) {
            value.forEach((item, index) => add(`${name}[${index}]`, item));
        } else if (isObject(value) && Object.keys(value).length > 0) {
            for (const [key, item] of Object.entries(value)) add(`${name}.${key}`, item);
        } else if (Array.isArray(value) && value.length > 0) {
            rows.push({ name, value: value.map(plainText).join(', ') });
        } else {
            rows.push({ name, value: plainText(value) });
        }
    };
    if (isObject(input)) for (const [key, value] of Object.entries(input)) add(key, value);
    return rows;
}

function plainText(value: unknown): string {
    if (value === null || value === undefined) return '';
    return typeof value === 'string' ? value : JSON.stringify(value);
}

// A step's line with what became of its run once the user undid it.
export function stepLine(t: Translator, line: string, undone: UndoneRun | undefined): string {
    if (!undone) return line;
    const { restored, kept, refused } = undone;
    if (restored === 0) return t('assistant.undone.none', { step: line });
    const count = restored + kept + refused;
    return restored === count
        ? t('assistant.undone.all', { step: line })
        : t('assistant.undone.some', { step: line, restored, count });
}

// The milliseconds until a step's Undo ends.
/** @internal */
export function undoTimeLeft({ expiresAt }: ToolUndo, now: number): number {
    return Math.max(0, Date.parse(expiresAt) - now);
}

type ConversationOptions = {
    // The panel's `assistant.conversationsUrl`.
    conversationsUrl: string;
    t: Translator;
    // As a first message opens the conversation, which a renderer keeps, so that a reload opens it again.
    onOpened?: (conversation: Conversation) => void;
    // As the conversation turns out to be deleted, as in another tab, so that a renderer keeps it no longer.
    onGone?: () => void;
};

// What a request failed with, for the user.
type ConversationFailure = {
    status: number;
    message: string;
    // In seconds, when the rate limit or the day's budget is spent.
    retryAfter?: number;
};

type ConversationSnapshot = {
    // None until a first message opens it.
    conversation: Conversation | undefined;
    messages: ConversationMessage[];
    // While the answer comes.
    reading: boolean;
    // What the last run failed with, from its stream.
    error?: string;
    // The seconds that the run waits for its provider, as on a rate limit, while it waits.
    waiting?: number;
    failure?: ConversationFailure;
};

type ConversationSession = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => ConversationSnapshot;
    setOptions: (options: ConversationOptions) => void;
    // Follows the run again as the network comes back and as a hidden page shows, and marks the calls that the page's
    // visits undo, until the function that it returns runs, which stops reading. The run goes on.
    start: () => () => void;
    open: (id: string) => Promise<void>;
    // Back to a new conversation.
    clear: () => void;
    // Ten references at most.
    send: (text: string, context?: ConversationMessageWrite['context']) => Promise<void>;
    // The user's answers to the proposals that wait.
    answer: (answers: ApprovalsWrite['answers']) => Promise<void>;
    stop: () => Promise<void>;
    // Reads the run in progress from where the server holds it, or nothing when none runs.
    follow: () => Promise<void>;
};

// A conversation with the assistant. The server holds it, so the browser sends the new message alone, and every answer
// comes as a stream that replays its message from the start: a lost connection follows the run again, and loses
// nothing.
export function createConversation(initial: ConversationOptions): ConversationSession {
    const listeners = new Set<() => void>();
    let options = initial;
    let snapshot: ConversationSnapshot = { conversation: undefined, messages: [], reading: false };
    let reading: AbortController | undefined;
    // The conversation that loads, which a message waits for. A later one takes its place, as a new conversation does.
    let opening: Promise<void> | undefined;
    let sent = 0;
    // The undone calls, which a stream that replays their message leaves out.
    let undone = new Map<string, UndoneRun>();

    const marked = (message: ConversationMessage): ConversationMessage => {
        let changed = false;
        const parts = message.parts.map((part) => {
            if (part.type !== 'dynamic-tool' || !part.output || !('summary' in part.output)) return part;
            const run = undone.get(part.toolCallId);
            if (!run || part.output.undone === run) return part;
            changed = true;
            return { ...part, output: { ...part.output, undone: run } };
        });
        return changed ? { ...message, parts } : message;
    };
    const show = (changes: Partial<ConversationSnapshot>) => {
        snapshot = { ...snapshot, ...changes };
        if (undone.size > 0) snapshot.messages = snapshot.messages.map(marked);
        listeners.forEach((listener) => listener());
    };
    const base = () => snapshot.conversation && conversationUrl(options.conversationsUrl, snapshot.conversation.id);
    const status = (): MessageStatus | undefined => snapshot.messages.at(-1)?.metadata.status;

    const place = (message: ConversationMessage) => {
        const at = snapshot.messages.findIndex((each) => each.id === message.id);
        return at < 0
            ? [...snapshot.messages, message]
            : snapshot.messages.map((each, index) => (index === at ? message : each));
    };
    const mark = (call: UndoneCall | undefined) => {
        if (!call || call.conversationId !== snapshot.conversation?.id) return;
        undone.set(call.toolCallId, call.undone);
        show({});
    };
    // `isKnown` when the request named a conversation, whose 404 says that it is gone.
    const fail = (failure: unknown, isKnown: boolean) => {
        const status = failure instanceof HttpResponseError ? failure.response.status : 0;
        const retryAfter = failure instanceof HttpResponseError ? Number(failure.response.headers['retry-after']) : NaN;
        const isGone = isKnown && status === 404;
        const message = isGone
            ? options.t('assistant.history.gone')
            : (errorMessage(failure) ?? describeError(options.t, status).title);
        if (isUnauthenticated(failure)) endSession(failure);
        show({ failure: { status, message, ...(Number.isFinite(retryAfter) && { retryAfter }) } });
        if (isGone) options.onGone?.();
    };

    // Reads the stream that `request` answers with, in place of one that is read already.
    const read = async (request: (signal: AbortSignal) => Promise<Response>, title?: string) => {
        reading?.abort();
        const controller = new AbortController();
        reading = controller;
        show({ reading: true, error: undefined, failure: undefined });
        const reader = createMessageReader();
        // A stream replays the outputs that the browser shows already. A write's new one changed the page's records.
        const ended = new Set(
            snapshot.messages.flatMap(({ parts }) =>
                parts.flatMap((part) =>
                    part.type === 'dynamic-tool' && part.state === 'output-available' ? [part.toolCallId] : [],
                ),
            ),
        );
        // The resources that the writes changed, `null` for an action of the panel's.
        const wrote = new Set<string | null>();
        try {
            const response = await request(controller.signal);
            await readChunks(response, (chunk) => {
                reader.read(chunk);
                if (chunk.type === 'tool-output-available' && 'suggestions' in chunk.output)
                    suggestEdits(chunk.toolCallId, chunk.output);
                const message = reader.message()!;
                if (chunk.type === 'tool-output-available' && !ended.has(chunk.toolCallId)) {
                    const call = message.parts.find(
                        (part) => part.type === 'dynamic-tool' && part.toolCallId === chunk.toolCallId,
                    );
                    if (call?.type === 'dynamic-tool' && WRITES.has(call.toolName)) {
                        const { resource } = call.input as { resource?: unknown };
                        wrote.add(typeof resource === 'string' ? resource : null);
                    }
                }
                const opened = !snapshot.conversation && title !== undefined;
                const conversation = opened
                    ? { id: message.metadata.conversationId, title, lastMessageAt: message.metadata.createdAt }
                    : snapshot.conversation;
                show({ conversation, messages: place(message), error: reader.error(), waiting: reader.waiting() });
                if (opened) options.onOpened?.(conversation!);
            });
        } catch (failure) {
            if (controller.signal.aborted) return;
            fail(failure, snapshot.conversation !== undefined);
        } finally {
            if (reading === controller) {
                reading = undefined;
                show({ reading: false, waiting: undefined });
            }
            if (wrote.size > 0) showWrites(wrote);
        }
    };

    const follow = () => {
        const url = base();
        return url ? read((signal) => requestStream('get', `${url}/run`, { signal })) : Promise.resolve();
    };

    const load = async (id: string, isCurrent: () => boolean) => {
        try {
            const { conversation, messages } = await requestJson<ConversationMessages>({
                method: 'get',
                url: conversationUrl(options.conversationsUrl, id),
            });
            if (!isCurrent()) return;
            for (const part of messages.flatMap(({ parts }) => parts))
                if (part.type === 'dynamic-tool') keepIconNodes(part.approval?.descriptor);
            undone = new Map(
                messages.flatMap(({ parts }) =>
                    parts.flatMap((part) =>
                        part.type === 'dynamic-tool' && part.output && 'summary' in part.output && part.output.undone
                            ? [[part.toolCallId, part.output.undone] as const]
                            : [],
                    ),
                ),
            );
            show({ conversation, messages });
        } catch (failure) {
            if (isCurrent()) fail(failure, true);
        }
    };

    const clear = () => {
        reading?.abort();
        opening = undefined;
        undone.clear();
        show({ conversation: undefined, messages: [], reading: false, error: undefined, failure: undefined });
    };

    return {
        subscribe: (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => snapshot,
        setOptions: (next) => {
            options = next;
        },
        start: () => {
            const resume = () => {
                if (!reading && document.visibilityState === 'visible' && status() === 'running') void follow();
            };
            window.addEventListener('online', resume);
            document.addEventListener('visibilitychange', resume);
            const unlisten = router.on('flash', ({ detail }) => mark((detail.flash as Flash).undone));
            return () => {
                unlisten();
                window.removeEventListener('online', resume);
                document.removeEventListener('visibilitychange', resume);
                reading?.abort();
            };
        },
        open: async (id) => {
            clear();
            const loaded = load(id, () => opening === loaded);
            opening = loaded;
            await loaded;
            if (opening !== loaded) return;
            opening = undefined;
            if (status() === 'running') await follow();
        },
        clear,
        send: async (text, context = []) => {
            if (opening) await opening;
            const url = base();
            const data: ConversationMessageWrite = { text, ...(context.length > 0 && { context }) };
            const mine: ConversationMessage = {
                id: `sent-${(sent += 1)}`,
                role: 'user',
                metadata: { conversationId: snapshot.conversation?.id ?? '', createdAt: new Date().toISOString() },
                parts: [{ type: 'text', text }],
            };
            show({ messages: [...snapshot.messages, mine] });
            const target = url ? `${url}/messages` : options.conversationsUrl;
            return read((signal) => requestStream('post', target, { data, signal }), url ? undefined : text);
        },
        answer: (answers) => {
            const url = base();
            if (!url) return Promise.resolve();
            // The call shows the user's answer at once, as the stream's replay then does.
            const messages = snapshot.messages.map((message) => ({
                ...message,
                parts: message.parts.map((part) => {
                    if (part.type !== 'dynamic-tool' || !part.approval) return part;
                    const answer = answers.find(({ id }) => id === part.approval!.id);
                    if (!answer) return part;
                    const { approved, reason } = answer;
                    const approval = { ...part.approval, approved, ...(reason !== undefined && { reason }) };
                    return { ...part, state: 'approval-responded' as const, approval };
                }),
            }));
            show({ messages });
            const data: ApprovalsWrite = { answers };
            return read((signal) => requestStream('post', `${url}/approvals`, { data, signal }));
        },
        stop: async () => {
            const url = base();
            if (!url) return;
            try {
                await requestJson({ method: 'delete', url: `${url}/run` });
            } catch (failure) {
                fail(failure, true);
            }
        },
        follow,
    };
}

// Whether its summary already names its one record, as `Publish “Rust in production”`.
/** @internal */
export function namesItsRecord(proposal: Proposal): boolean {
    return proposal.records.length === 1 && (proposal.count ?? 1) === 1;
}
