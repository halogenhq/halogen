<script lang="ts">
    import type { ResourcesIndexProps, WithOnceProps } from '@halogenhq/core';
    import { emptyStateCreates } from '@halogenhq/core/table';
    import { usePage } from '@inertiajs/svelte';
    import PlusIcon from '@lucide/svelte/icons/plus';
    import { ResourceHeaderActions } from '@/components/actions/header-actions';
    import CreateButton from '@/components/create-button.svelte';

    // The header's actions of a resource's list, after the New button.
    const page = usePage<WithOnceProps<ResourcesIndexProps, 'resource'>>();
    const list = $derived(page.props);
    const creates = $derived(list.canCreate && !emptyStateCreates(list.resource, list.records, list.query));
</script>

{#snippet primary()}
    <CreateButton size="lg" resource={list.resource} isSimple={!!list.simple}>
        {#snippet icon()}<PlusIcon data-icon="inline-start" />{/snippet}
    </CreateButton>
{/snippet}

<ResourceHeaderActions
    resource={list.resource}
    actions={list.headerActions}
    states={list.actionStates}
    deepLinks
    primary={creates ? primary : undefined}
/>
