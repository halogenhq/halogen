<script lang="ts">
    import { listProps, type ListScene } from '@halogenhq/conformance/scene';
    import { withLazyStates } from '@halogenhq/core/table';
    import RelationManagerTable from '@/components/relation-managers/relation-manager-table.svelte';
    import DataTable from '@/components/table/data-table.svelte';

    // A relation manager's table when the scene has header actions.
    let { scene }: { scene: ListScene } = $props();
    const resource = $derived(scene.resource);
    const given = $derived(scene.props);
    const list = $derived(listProps(scene));
</script>

{#if resource.table.headerActions.length > 0}
    <RelationManagerTable
        name="posts"
        owner={{ ...resource, slug: 'staff' }}
        record={{ id: 1, name: 'Ada Lovelace' }}
    />
{:else}
    <DataTable
        {resource}
        records={withLazyStates(list.paginator, given?.lazyStates, resource.recordRouteKeyName)}
        can={list.can}
        recordActions={list.recordActions}
        bulkActions={list.bulkActions}
        toolbarStates={list.toolbarStates}
        query={list.query}
        groups={given?.groups}
        boardColumns={given?.boardColumns}
        plannerRows={given?.plannerRows}
        recordParents={given?.recordParents}
        filterIndicators={given?.filterIndicators}
        summaries={given?.allSummaries && { page: given.pageSummaries, all: given.allSummaries }}
        tabCounts={given?.tabCounts}
        searchCapped={given?.searchCapped}
        savedViews={given?.savedViews}
        url="/admin/posts"
    />
{/if}
