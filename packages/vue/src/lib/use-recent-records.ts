import { rememberRecord, type Resource, type ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { watch } from 'vue';

export function useRecentRecordTracking() {
    const page = usePage<{ resource?: Resource; record?: ResourceRecord }>();
    watch(
        () => [page.component, page.url],
        () => rememberRecord(page),
        { flush: 'post', immediate: !import.meta.env.SSR },
    );
}
