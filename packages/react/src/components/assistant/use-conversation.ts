import { readJson, removeStorage, userStorageKey, writeJson } from '@halogenhq/core';
import { createConversation } from '@halogenhq/core/assistant';
import { useEffect, useLayoutEffect, useState } from 'react';
import { useSnapshot } from '@/hooks/use-snapshot';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';

// The user's conversation, which a reload opens again from the ID that the browser keeps, by user and panel.
export function useConversation(conversationsUrl: string) {
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const kept = userStorageKey('assistant', { auth, panel }, panel.path);
    const options = { conversationsUrl, t, onOpened: ({ id }: { id: string }) => writeJson(kept, id, 'text') };
    const [session] = useState(() => createConversation(options));
    useLayoutEffect(() => session.setOptions(options));
    useEffect(() => {
        const stop = session.start();
        const id = readJson(kept, 'text');
        if (id) void session.open(id);
        return stop;
        // The key names the user and the panel, which the layout keeps.
    }, [session]);
    const snapshot = useSnapshot(session, (snapshot) => snapshot);
    return {
        ...snapshot,
        session,
        // A new conversation, whose first message opens it.
        restart: () => {
            removeStorage(kept);
            session.clear();
        },
    };
}
