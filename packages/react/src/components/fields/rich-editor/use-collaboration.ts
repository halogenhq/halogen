import type { Broadcasting, PanelUser } from '@halogenhq/core';
import type { AnyExtension, JSONContent } from '@tiptap/core';
import { useEffect, useEffectEvent, useState } from 'react';
import type { collaborate } from './collaboration';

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
 * whether it holds the draft or the saved value, whether it started the draft from the saved value, and whether the
 * server refused to let the user join it, as when a condition disables the field on the record's saved values.
 */
export type Collaborating = { extensions: AnyExtension[]; ready: boolean; seeded: boolean; refused: boolean };

const LOADING: Collaborating = { extensions: [], ready: false, seeded: false, refused: false };

/** The key of `target`'s document: its record and field. */
export function documentKey(target: Pick<CollaborationTarget, 'record' | 'name'>): string {
    return `${target.record.url}\n${target.record.presence}\n${target.name}`;
}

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
