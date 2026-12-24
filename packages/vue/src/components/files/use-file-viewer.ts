import type { ShownFile } from '@halogenhq/core/files';
import { h, markRaw, ref, toValue, type Component, type FunctionalComponent, type MaybeRefOrGetter } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { lazyPart } from '@/lib/lazy';

const load = () => import('@/components/files/file-viewer.vue');
const FileViewer = lazyPart(load);

// For what opens a file: the viewer's code starts as a pointer presses it or the focus reaches it.
const intent = { onPointerdown: () => void load(), onFocus: () => void load() };

export type FileOpeners = {
    opener: (index: number) => { onClick: () => void; onPointerdown: () => void; onFocus: () => void };
    // Rendered beside the openers.
    viewer: Component;
};

// One viewer over `files`, each of which `opener(index)` opens.
export function useFileViewer(files: MaybeRefOrGetter<ShownFile[]>): FileOpeners {
    const shown = ref<{ index: number; open: boolean } | null>(null);
    const viewer: FunctionalComponent = () => {
        const all = toValue(files);
        if (!shown.value || all.length === 0) return null;
        const { index, open } = shown.value;
        return h(PartSuspense, null, () =>
            h(FileViewer, {
                files: all,
                // A refresh can leave fewer files than there were.
                index: Math.min(index, all.length - 1),
                open,
                'onUpdate:index': (next: number) => (shown.value = { index: next, open: true }),
                onClose: () => shown.value && (shown.value = { ...shown.value, open: false }),
                onClosed: () => (shown.value = null),
            }),
        );
    };
    return {
        opener: (index) => ({ ...intent, onClick: () => (shown.value = { index, open: true }) }),
        viewer: markRaw(viewer),
    };
}
