import type { PanelUser } from '@halogenhq/core';
import { documentKey, type Collaborating, type CollaborationTarget } from '@halogenhq/core/rich-editor';
import type { collaborate } from '@halogenhq/core/rich-editor-collaboration';
import type { AnyExtension } from '@tiptap/core';
import { useEffect, useEffectEvent, useState } from 'react';
import { realtime } from '@/lib/realtime';

const LOADING: Collaborating = { extensions: [], ready: false, seeded: false, refused: false };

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
    const start = useEffectEvent((run: typeof collaborate) =>
        run(realtime, target!, extensions, user, setCollaborating),
    );

    useEffect(() => {
        if (key === null) return;
        let left = false;
        let stop = () => {};
        void import('@halogenhq/core/rich-editor-collaboration').then((module) => {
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
