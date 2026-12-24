import { afterWrites } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { computed, inject, type ComputedRef, type InjectionKey } from 'vue';

// The page's props that hold the files below it, whose URLs expire. A part that JSON answered has none. `FileProps`
// provides them.
export const FILE_PROPS: InjectionKey<ComputedRef<readonly string[] | null>> = Symbol('halogen-file-props');

export const RECORD_FILES = ['record'];
export const FORM_FILES = ['fileUrls', 'downloadUrls', 'fileDetails'];

export type FileRefresh = () => Promise<void>;

// Asks for them again, under the user's policy. It settles whatever the answer is.
export function useFileRefresh(): ComputedRef<FileRefresh | null> {
    const props = inject(FILE_PROPS, null);
    return computed(() => {
        const only = props?.value;
        if (!only) return null;
        return async () => {
            await afterWrites();
            await new Promise<void>((resolve) => {
                router.reload({ only: [...only], preserveErrors: true, onFinish: () => resolve() });
            });
        };
    });
}
