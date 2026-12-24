import type { SavedView, SavedViewWrite } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';

export type Naming = { kind: 'save' } | { kind: 'copy'; view: SavedView } | { kind: 'rename'; view: SavedView };

export type WriteErrors = Record<string, string> | undefined;

// A partial reload also keeps the server from opening the list with the user's default view.
export function write(method: 'post' | 'patch' | 'delete', url: string, data: SavedViewWrite) {
    return new Promise<WriteErrors>((resolve) => {
        let failed: WriteErrors;
        router.visit(url, {
            method,
            data: { ...data, layout: data.layout && { ...data.layout } },
            only: ['savedViews'],
            preserveState: true,
            preserveScroll: true,
            onError: (errors) => {
                failed = errors;
            },
            onFinish: () => resolve(failed),
        });
    });
}
