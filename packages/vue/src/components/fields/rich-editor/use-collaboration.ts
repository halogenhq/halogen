import type { PanelUser } from '@halogenhq/core';
import { documentKey, type Collaborating, type CollaborationTarget } from '@halogenhq/core/rich-editor';
import type { AnyExtension } from '@tiptap/core';
import { computed, shallowRef, watch, type ComputedRef } from 'vue';
import { realtime } from '@/lib/realtime';

const LOADING: Collaborating = { extensions: [], ready: false, seeded: false, refused: false };

// `extensions` are the editor's own, which read its saved value, and `user` the one whose caret the others see. Both
// and the content are read when the document starts. The document's code and Yjs load only here.
export function useCollaboration(
    target: () => CollaborationTarget | null,
    extensions: () => AnyExtension[],
    user: () => Pick<PanelUser, 'id' | 'name' | 'avatarUrl'> | null,
): ComputedRef<Collaborating | null> {
    const collaborating = shallowRef(LOADING);
    const key = computed(() => {
        const shared = target();
        return shared ? documentKey(shared) : null;
    });
    watch(
        [key, () => user()?.id],
        ([shared], _, onCleanup) => {
            if (shared === null) return;
            let left = false;
            let stop = () => {};
            void import('@halogenhq/core/rich-editor-collaboration').then(({ collaborate }) => {
                const started = target();
                if (left || !started) return;
                stop = collaborate(realtime, started, extensions(), user(), (next) => (collaborating.value = next));
            });
            onCleanup(() => {
                left = true;
                stop();
                collaborating.value = LOADING;
            });
        },
        { immediate: true, flush: 'post' },
    );
    return computed(() => (key.value === null ? null : collaborating.value));
}
