import type { PanelUser } from '@halogenhq/core';
import { documentKey, type Collaborating, type CollaborationTarget } from '@halogenhq/core/rich-editor';
import type { AnyExtension } from '@tiptap/core';
import { realtime } from '@/lib/realtime';
import type { Current } from '@/lib/use-snapshot.svelte';

const LOADING: Collaborating = { extensions: [], ready: false, seeded: false, refused: false };

// `extensions` are the editor's own, which read its saved value, and `user` the one whose caret the others see. Both
// and the content are read when the document starts. The document's code and Yjs load only here.
export function useCollaboration(
    target: () => CollaborationTarget | null,
    extensions: () => AnyExtension[],
    user: () => Pick<PanelUser, 'id' | 'name' | 'avatarUrl'> | null,
): Current<Collaborating | null> {
    let collaborating = $state.raw(LOADING);
    const key = $derived.by(() => {
        const shared = target();
        return shared ? documentKey(shared) : null;
    });
    const person = $derived(user()?.id);
    $effect(() => {
        void person;
        if (key === null) return;
        let left = false;
        let stop = () => {};
        void import('@halogenhq/core/rich-editor-collaboration').then(({ collaborate }) => {
            const started = target();
            if (left || !started) return;
            stop = collaborate(realtime, started, extensions(), user(), (next) => (collaborating = next));
        });
        return () => {
            left = true;
            stop();
            collaborating = LOADING;
        };
    });
    return {
        get current() {
            return key === null ? null : collaborating;
        },
    };
}
