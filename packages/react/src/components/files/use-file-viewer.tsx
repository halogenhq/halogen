import type { ShownFile } from '@halogenhq/core/files';
import { useState, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { lazyExport } from '@/lib/lazy';

const load = () => import('@/components/files/file-viewer');
const FileViewer = lazyExport(load, 'FileViewer');

// For what opens a file: the viewer's code starts as a pointer presses it or the focus reaches it.
const intent = { onPointerDown: () => void load(), onFocus: () => void load() };

export type FileOpeners = {
    opener: (index: number) => { onClick: () => void; onPointerDown: () => void; onFocus: () => void };
    // Rendered beside the openers.
    viewer: ReactNode;
};

// One viewer over `files`, each of which `opener(index)` opens.
export function useFileViewer(files: ShownFile[]): FileOpeners {
    const [shown, setShown] = useState<{ index: number; open: boolean } | null>(null);
    return {
        opener: (index) => ({ ...intent, onClick: () => setShown({ index, open: true }) }),
        // A refresh can leave fewer files than there were.
        viewer: shown && files.length > 0 && (
            <Suspense fallback={null}>
                <FileViewer
                    files={files}
                    index={Math.min(shown.index, files.length - 1)}
                    open={shown.open}
                    onIndexChange={(index) => setShown({ index, open: true })}
                    onClose={() => setShown((current) => current && { ...current, open: false })}
                    onClosed={() => setShown(null)}
                />
            </Suspense>
        ),
    };
}
