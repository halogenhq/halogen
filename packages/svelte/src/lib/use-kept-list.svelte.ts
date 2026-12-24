import { listOf, recordUrl, withList, type Resource, type ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/svelte';
import { usePanel } from '@/lib/panel-context.svelte';

// What keeps the list that the user came from on a link of a record's page to another page of the record.
export function useKeptList(): (url: string) => string {
    const panel = usePanel();
    const page = usePage<{ resource?: Resource; record?: ResourceRecord }>();
    const list = $derived(listOf(page.url));
    const address = $derived.by(() => {
        const { resource, record } = page.props;
        return resource && record && recordUrl(`${panel.current.path}/${resource.slug}`, resource, record);
    });
    return (url) => (list === undefined || address === undefined ? url : withList(url, address, list));
}
