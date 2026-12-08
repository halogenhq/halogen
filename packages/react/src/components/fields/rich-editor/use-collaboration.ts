import type { Broadcasting, PanelUser } from '@halogenhq/core';
import type { AnyExtension, JSONContent } from '@tiptap/core';
import { useEffect, useState } from 'react';

/** Where a collaborative editor's document lives. */
export type CollaborationTarget = {
    /** The record's URL and presence channel, which the field's sync route and channel hang under. */
    record: { url: string; presence: string };
    name: string;
    broadcasting: Broadcasting;
    /** Where the field's document starts from without a draft: the editor's content for the saved value. */
    content: () => string | JSONContent;
};

/**
 * A collaborative editor's document as it loads: the extensions that bind the editor to it, none until they load,
 * whether it holds the draft or the saved value, and whether it started the draft from the saved value.
 */
export type Collaborating = { extensions: AnyExtension[]; ready: boolean; seeded: boolean };

const LOADING: Collaborating = { extensions: [], ready: false, seeded: false };

/**
 * Syncs the document of `target`, a collaborative editor's, once per field and record, with `extensions`, the editor's
 * own, which read its saved value, and `user`, whose caret the others see. The document's code and Yjs load only here.
 */
export function useCollaboration(
    target: CollaborationTarget | null,
    extensions: AnyExtension[],
    user: Pick<PanelUser, 'id' | 'name' | 'avatarUrl'> | null,
): Collaborating | null {
    const [collaborating, setCollaborating] = useState(LOADING);
    const key = target ? `${target.record.url}\n${target.record.presence}\n${target.name}` : null;

    useEffect(() => {
        if (!target) return;
        let left = false;
        let stop = () => {};
        void import('./collaboration').then(({ collaborate }) => {
            if (!left) stop = collaborate(target, extensions, user, setCollaborating);
        });
        return () => {
            left = true;
            stop();
            setCollaborating(LOADING);
        };
        // The content, the extensions and the user are read when the document starts.
    }, [key, user?.id]);

    return target ? collaborating : null;
}
