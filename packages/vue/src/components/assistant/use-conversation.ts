import { readJson, removeStorage, userStorageKey, writeJson } from '@halogenhq/core';
import { createConversation } from '@halogenhq/core/assistant';
import { computed, onMounted, onUnmounted, watchEffect } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';
import { useBrowserState } from '@/lib/use-hydrated';
import { useSnapshot } from '@/lib/use-snapshot';

// The user's conversation, which a reload and the assistant's next opening show again from the ID that the browser
// keeps, by user and panel. While it opens, it shows neither as empty nor with the suggestions.
export function useConversation(conversationsUrl: () => string) {
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const kept = userStorageKey('assistant', { auth: auth.value, panel: panel.value }, panel.value.path);
    const isKept = useBrowserState(
        () => false,
        () => readJson(kept, 'text') !== null,
    );
    const forget = () => {
        removeStorage(kept);
        isKept.value = false;
    };
    const options = () => ({
        conversationsUrl: conversationsUrl(),
        t,
        onOpened: ({ id }: { id: string }) => writeJson(kept, id, 'text'),
        onGone: forget,
    });
    const session = createConversation(options());
    watchEffect(() => session.setOptions(options()));
    let stop: (() => void) | undefined;
    onMounted(() => {
        stop = session.start();
        const id = readJson(kept, 'text');
        if (id) void session.open(id);
    });
    onUnmounted(() => stop?.());
    const conversation = useSnapshot(session, (snapshot) => snapshot);
    return {
        conversation,
        session,
        opening: computed(() => isKept.value && !conversation.value.conversation && !conversation.value.failure),
        // One of the user's earlier conversations.
        open: (id: string) => {
            writeJson(kept, id, 'text');
            isKept.value = true;
            void session.open(id);
        },
        // A new conversation, whose first message opens it.
        restart: () => {
            forget();
            session.clear();
        },
    };
}
