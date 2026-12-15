import type { Broadcasting, PanelUser } from '@halogenhq/core';
import type { AnyExtension, JSONContent } from '@tiptap/core';
import { useEffect, useEffectEvent, useState } from 'react';
import type { collaborate } from './collaboration';

export type CollaborationTarget = {
    // The field's sync route and channel hang under the record's URL and presence channel.
    record: { url: string; presence: string };
    name: string;
    broadcasting: Broadcasting;
    // The document starts from the saved value without a draft.
    content: () => string | JSONContent;
};

// `seeded` says that the document started the draft from the saved value, and `refused` that the server didn't let the
// user join it, as when a condition disables the field on the record's saved values.
export type Collaborating = { extensions: AnyExtension[]; ready: boolean; seeded: boolean; refused: boolean };

const LOADING: Collaborating = { extensions: [], ready: false, seeded: false, refused: false };

export function documentKey(target: Pick<CollaborationTarget, 'record' | 'name'>): string {
    return `${target.record.url}\n${target.record.presence}\n${target.name}`;
}

// `extensions` are the editor's own, which read its saved value, and `user` the one whose caret the others see. The
// document's code and Yjs load only here.
export function useCollaboration(
    target: CollaborationTarget | null,
    extensions: AnyExtension[],
    user: Pick<PanelUser, 'id' | 'name' | 'avatarUrl'> | null,
): Collaborating | null {
    const [collaborating, setCollaborating] = useState(LOADING);
    const key = target ? documentKey(target) : null;
    // The content, the extensions and the user are read when the document starts.
    const start = useEffectEvent((run: typeof collaborate) => run(target!, extensions, user, setCollaborating));

    useEffect(() => {
        if (key === null) return;
        let left = false;
        let stop = () => {};
        void import('./collaboration').then((module) => {
            if (!left) stop = start(module.collaborate);
        });
        return () => {
            left = true;
            stop();
            setCollaborating(LOADING);
        };
    }, [key, user?.id]);

    return target ? collaborating : null;
}
