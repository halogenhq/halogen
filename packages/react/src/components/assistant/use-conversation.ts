import { readJson, removeStorage, userStorageKey, writeJson } from '@halogenhq/core';
import { createConversation } from '@halogenhq/core/assistant';
import { useEffect, useLayoutEffect, useState } from 'react';
import { useBrowserState } from '@/hooks/use-hydrated';
import { useSnapshot } from '@/hooks/use-snapshot';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';

// The user's conversation, which a reload and the assistant's next opening show again from the ID that the browser
// keeps, by user and panel. While it opens, it shows neither as empty nor with the suggestions.
export function useConversation(conversationsUrl: string) {
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const kept = userStorageKey('assistant', { auth, panel }, panel.path);
    const [isKept, setIsKept] = useBrowserState(
        () => false,
        () => readJson(kept, 'text') !== null,
    );
    const forget = () => {
        removeStorage(kept);
        setIsKept(false);
    };
    const options = {
        conversationsUrl,
        t,
        onOpened: ({ id }: { id: string }) => writeJson(kept, id, 'text'),
        onGone: forget,
    };
    const [session] = useState(() => createConversation(options));
    useLayoutEffect(() => session.setOptions(options));
    useEffect(() => {
        const stop = session.start();
        const id = readJson(kept, 'text');
        if (id) void session.open(id);
        return stop;
    }, [session, kept]);
    const snapshot = useSnapshot(session, (snapshot) => snapshot);
    return {
        ...snapshot,
        session,
        opening: isKept && !snapshot.conversation && !snapshot.failure,
        // One of the user's earlier conversations.
        open: (id: string) => {
            writeJson(kept, id, 'text');
            setIsKept(true);
            void session.open(id);
        },
        // A new conversation, whose first message opens it.
        restart: () => {
            forget();
            session.clear();
        },
    };
}
