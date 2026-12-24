import type { Form } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { startRecordModal } from '@/lib/page-chunks';

// The modal's code starts with the visit that asks for its data (`recordModalUrl`), rather than once the data arrives.
export function useRecordModalStart(form: () => Form | undefined) {
    $effect(() => {
        const drawn = form();
        if (!drawn) return;
        return router.on('start', ({ detail: { visit } }) => {
            const { searchParams } = visit.url;
            if (searchParams.has('create')) startRecordModal(drawn, 'create');
            else if (searchParams.has('edit')) startRecordModal(drawn, 'edit');
        });
    });
}
