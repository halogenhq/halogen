import { listOf, recordUrl, withList, type Resource, type ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { computed, type ComputedRef } from 'vue';
import { usePanel } from '@/lib/panel-context';

// What keeps the list that the user came from on a link of a record's page to another page of the record.
export function useKeptList(): ComputedRef<(url: string) => string> {
    const panel = usePanel();
    const page = usePage<{ resource?: Resource; record?: ResourceRecord }>();
    return computed(() => {
        const { resource, record } = page.props;
        const list = listOf(page.url);
        if (list === undefined || !resource || !record) return (url) => url;
        const address = recordUrl(`${panel.value.path}/${resource.slug}`, resource, record);
        return (url) => withList(url, address, list);
    });
}
