import { listOf, recordUrl, withList, type Resource, type ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { usePanel } from '@/lib/panel-context';

// What keeps the list that the user came from on a link of a record's page to another page of the record.
export function useKeptList(): (url: string) => string {
    const panel = usePanel();
    const page = usePage<{ resource?: Resource; record?: ResourceRecord }>();
    const { resource, record } = page.props;
    const list = listOf(page.url);
    if (list === undefined || !resource || !record) return (url) => url;
    const address = recordUrl(`${panel.path}/${resource.slug}`, resource, record);
    return (url) => withList(url, address, list);
}
