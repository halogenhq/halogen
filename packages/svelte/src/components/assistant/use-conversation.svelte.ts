import { readJson, removeStorage, userStorageKey, writeJson } from '@halogenhq/core';
import { createConversation } from '@halogenhq/core/assistant';
import { onMount } from 'svelte';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context.svelte';
import { useBrowserState } from '@/lib/use-hydrated.svelte';
import { useSession } from '@/lib/use-session.svelte';
import { useSnapshot } from '@/lib/use-snapshot.svelte';

// The user's conversation, which a reload and the assistant's next opening show again from the ID that the browser
// keeps, by user and panel. While it opens, it shows neither as empty nor with the suggestions.
export function useConversation(conversationsUrl: () => string) {
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const kept = userStorageKey('assistant', { auth: auth.current, panel: panel.current }, panel.current.path);
    const isKept = useBrowserState(
        () => false,
        () => readJson(kept, 'text') !== null,
    );
    const forget = () => {
        removeStorage(kept);
        isKept.current = false;
    };
    const session = useSession(createConversation, () => ({
        conversationsUrl: conversationsUrl(),
        t,
        onOpened: ({ id }: { id: string }) => writeJson(kept, id, 'text'),
        onGone: forget,
    }));
    onMount(() => {
        const id = readJson(kept, 'text');
        if (id) void session.open(id);
    });
    const conversation = useSnapshot(session, (snapshot) => snapshot);
    return {
        conversation,
        session,
        get opening() {
            return isKept.current && !conversation.current.conversation && !conversation.current.failure;
        },
        // One of the user's earlier conversations.
        open: (id: string) => {
            writeJson(kept, id, 'text');
            isKept.current = true;
            void session.open(id);
        },
        // A new conversation, whose first message opens it.
        restart: () => {
            forget();
            session.clear();
        },
    };
}
