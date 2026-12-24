import type { ShownFile } from '@halogenhq/core/files';

export type ShownPlace = { index: number; open: boolean };

export type FileOpeners = {
    // The attributes of what opens a file.
    opener: (index: number) => { onclick: () => void; onpointerdown: () => void; onfocus: () => void };
    readonly files: ShownFile[];
    shown: ShownPlace | null;
};

export const loadViewer = () => import('@/components/files/file-viewer.svelte');

// The viewer's code starts as a pointer presses what opens a file or the focus reaches it.
const intent = { onpointerdown: () => void loadViewer(), onfocus: () => void loadViewer() };

// One viewer over `files`, each of which `opener(index)` opens, and which `OpenedFile` draws beside them.
export function useFileViewer(files: () => ShownFile[]): FileOpeners {
    let shown = $state.raw<ShownPlace | null>(null);
    return {
        opener: (index) => ({ ...intent, onclick: () => (shown = { index, open: true }) }),
        get files() {
            return files();
        },
        get shown() {
            return shown;
        },
        set shown(next) {
            shown = next;
        },
    };
}
