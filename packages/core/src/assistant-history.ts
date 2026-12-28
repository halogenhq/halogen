// The user's conversations with the assistant: their requests, and the list that the assistant's header opens.
import { HttpResponseError } from '@inertiajs/core';
import type { Conversation, ConversationPage, ConversationWrite } from './contract.gen';
import { describeError } from './errors';
import type { Translator } from './i18n';
import { endSession } from './session-ended';
import { errorMessage, isUnauthenticated, requestJson } from './writes';

// The longest title that the server takes, in characters.
/** @internal */
export const CONVERSATION_TITLE_LIMIT = 255;

export function conversationUrl(conversationsUrl: string, id: string): string {
    return `${conversationsUrl}/${encodeURIComponent(id)}`;
}

// The user's conversations, the last one used first, a page at a time.
export function listConversations(conversationsUrl: string, cursor?: string): Promise<ConversationPage> {
    return requestJson({ method: 'get', url: conversationsUrl, params: cursor ? { cursor } : undefined });
}

export function renameConversation(conversationsUrl: string, id: string, title: string): Promise<Conversation> {
    const data: ConversationWrite = { title };
    return requestJson({ method: 'patch', url: conversationUrl(conversationsUrl, id), data });
}

export function deleteConversation(conversationsUrl: string, id: string): Promise<void> {
    return requestJson({ method: 'delete', url: conversationUrl(conversationsUrl, id) });
}

type ConversationListOptions = {
    // The panel's `assistant.conversationsUrl`.
    conversationsUrl: string;
    t: Translator;
    // What a rename or a delete failed with, for the user.
    onFailure: (message: string) => void;
};

type ConversationListSnapshot = {
    conversations: Conversation[];
    loading: boolean;
    // The last page didn't load.
    failed: boolean;
    hasMore: boolean;
};

type ConversationListSession = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => ConversationListSnapshot;
    setOptions: (options: ConversationListOptions) => void;
    // The first page, then the one after what shows.
    load: () => Promise<void>;
    // Whether it has the new title.
    rename: (id: string, title: string) => Promise<boolean>;
    // Leaves the list at once, and comes back if the server refuses. Whether it is gone.
    remove: (id: string) => Promise<boolean>;
};

// The list of the user's conversations, which another tab may change meanwhile: one that it deleted leaves the list
// here once the user acts on it.
export function createConversationList(initial: ConversationListOptions): ConversationListSession {
    const listeners = new Set<() => void>();
    let options = initial;
    let snapshot: ConversationListSnapshot = { conversations: [], loading: false, failed: false, hasMore: false };
    let cursor: string | undefined;

    const show = (changes: Partial<ConversationListSnapshot>) => {
        snapshot = { ...snapshot, ...changes };
        listeners.forEach((listener) => listener());
    };
    const without = (id: string) => snapshot.conversations.filter((each) => each.id !== id);
    // The answer of a failed write, and whether the conversation is gone.
    const refused = (failure: unknown) => {
        const status = failure instanceof HttpResponseError ? failure.response.status : 0;
        if (isUnauthenticated(failure)) endSession(failure);
        else if (status !== 404) options.onFailure(errorMessage(failure) ?? describeError(options.t, status).title);
        return status === 404;
    };

    // The page after `cursor`, which has none once its conversation was deleted.
    const after = async (cursor: string): Promise<ConversationPage | undefined> => {
        try {
            return await listConversations(options.conversationsUrl, cursor);
        } catch (failure) {
            if (failure instanceof HttpResponseError && failure.response.status === 404) return undefined;
            throw failure;
        }
    };
    // The list again, up to more than the `count` that it shows.
    const fromTheStart = async (count: number) => {
        let conversations: Conversation[] = [];
        let nextCursor: string | undefined;
        do {
            const page = await listConversations(options.conversationsUrl, nextCursor);
            conversations = merged(conversations, page.data);
            nextCursor = page.nextCursor;
        } while (nextCursor !== undefined && conversations.length <= count);
        return { conversations, nextCursor };
    };

    const load = async () => {
        if (snapshot.loading) return;
        show({ loading: true, failed: false });
        try {
            const next = cursor === undefined ? undefined : await after(cursor);
            const { conversations, nextCursor } = next?.data.length
                ? { conversations: merged(snapshot.conversations, next.data), nextCursor: next.nextCursor }
                : await fromTheStart(snapshot.conversations.length);
            cursor = nextCursor;
            show({ conversations, hasMore: cursor !== undefined, loading: false });
        } catch (failure) {
            if (isUnauthenticated(failure)) endSession(failure);
            show({ loading: false, failed: true });
        }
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
        load,
        rename: async (id, title) => {
            try {
                const renamed = await renameConversation(options.conversationsUrl, id, title);
                show({ conversations: snapshot.conversations.map((each) => (each.id === id ? renamed : each)) });
                return true;
            } catch (failure) {
                if (!refused(failure)) return false;
                show({ conversations: without(id) });
                options.onFailure(options.t('assistant.history.gone'));
                return true;
            }
        },
        remove: async (id) => {
            const at = snapshot.conversations.findIndex((each) => each.id === id);
            const conversation = snapshot.conversations[at];
            if (!conversation) return true;
            show({ conversations: without(id) });
            try {
                await deleteConversation(options.conversationsUrl, id);
            } catch (failure) {
                if (!refused(failure)) {
                    const rest = without(id);
                    show({ conversations: [...rest.slice(0, at), conversation, ...rest.slice(at)] });
                    return false;
                }
            }
            if (snapshot.conversations.length === 0 && snapshot.hasMore) void load();
            return true;
        },
    };
}

// A conversation used since moves up on the server, so a later page may bring it again.
function merged(shown: Conversation[], page: Conversation[]): Conversation[] {
    const ids = new Set(shown.map(({ id }) => id));
    return [...shown, ...page.filter(({ id }) => !ids.has(id))];
}
