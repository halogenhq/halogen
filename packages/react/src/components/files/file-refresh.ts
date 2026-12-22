import { afterWrites } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { createContext, use, useMemo } from 'react';

// The page's props that hold the files below it, whose URLs expire. A part that JSON answered has none.
export const FileProps = createContext<readonly string[] | null>(null);

export const RECORD_FILES = ['record'];
export const FORM_FILES = ['fileUrls', 'downloadUrls', 'fileDetails'];

export type FileRefresh = () => Promise<void>;

// Asks for them again, under the user's policy. It settles whatever the answer is.
export function useFileRefresh(): FileRefresh | null {
    const props = use(FileProps);
    return useMemo(
        () =>
            props &&
            (async () => {
                await afterWrites();
                await new Promise<void>((resolve) => {
                    router.reload({ only: [...props], preserveErrors: true, onFinish: () => resolve() });
                });
            }),
        [props],
    );
}
