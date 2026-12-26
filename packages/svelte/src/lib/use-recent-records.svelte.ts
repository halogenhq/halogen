import { rememberRecord, type Resource, type ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/svelte';
import { untrack } from 'svelte';

export function useRecentRecordTracking() {
    const page = usePage<{ resource?: Resource; record?: ResourceRecord }>();
    $effect(() => {
        const { component, url: _url } = page;
        untrack(() => rememberRecord({ component, props: page.props }));
    });
}
