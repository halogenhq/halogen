import { afterWrites } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { getContext } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

// The page's props that hold the files below it, whose URLs expire. A part that JSON answered has none. `FileProps`
// provides them.
export const FILE_PROPS = Symbol('halogen-file-props');

export const RECORD_FILES = ['record'];
export const FORM_FILES = ['fileUrls', 'downloadUrls', 'fileDetails'];

export function useFileProps(): Current<readonly string[] | null> {
    return getContext<Current<readonly string[] | null> | undefined>(FILE_PROPS) ?? { current: null };
}

export type FileRefresh = () => Promise<void>;

// Asks for them again, under the user's policy. It settles whatever the answer is.
export function useFileRefresh(): Current<FileRefresh | null> {
    const props = useFileProps();
    return {
        get current() {
            const only = props.current;
            if (!only) return null;
            return async () => {
                await afterWrites();
                await new Promise<void>((resolve) => {
                    router.reload({ only: [...only], preserveErrors: true, onFinish: () => resolve() });
                });
            };
        },
    };
}
