<script lang="ts">
    import { managerProp, type RelationManagerTable, type Resource, type ResourceRecord } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import ManagerTable from './manager-table.svelte';

    // The table's state lives under the relation's name in the page's query string, and each write reloads the manager's
    // table alone. The heading and the header's actions open the table's card. Without a heading, the actions sit in its
    // toolbar beside the search, or above it on a narrow list.
    let {
        name,
        owner,
        record,
        readOnly,
        heading,
    }: {
        // Names the manager's URLs and its table's query string keys.
        name: string;
        owner: Resource;
        record: ResourceRecord;
        readOnly: boolean;
        // A section's heading, which shares the row of the header's actions.
        heading?: Snippet;
    } = $props();

    const page = usePage();
    const table = $derived(page.props[managerProp(name)] as RelationManagerTable | undefined);
</script>

{#if table}
    <ManagerTable {name} {owner} {record} {readOnly} {table} {heading} />
{/if}
