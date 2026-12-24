import type { Form } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { watchPostEffect } from 'vue';
import { startRecordModal } from '@/lib/page-chunks';

// The modal's code starts with the visit that asks for its data (`recordModalUrl`), rather than once the data arrives.
export function useRecordModalStart(form: () => Form | undefined) {
    watchPostEffect((onCleanup) => {
        const shown = form();
        if (!shown) return;
        onCleanup(
            router.on('start', ({ detail: { visit } }) => {
                const { searchParams } = visit.url;
                if (searchParams.has('create')) startRecordModal(shown, 'create');
                else if (searchParams.has('edit')) startRecordModal(shown, 'edit');
            }),
        );
    });
}
