<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const RelationManagerTable = lazyPart(chunks.relationManager, 'RelationManagerTable');
</script>

<script lang="ts">
    import {
        managerProp,
        type NavigationBadge,
        type RelationManagerTab,
        type Resource,
        type ResourceRecord,
    } from '@halogenhq/core';
    import Icon from '@/components/icon.svelte';
    import TableSkeleton from '@/components/relation-managers/manager-skeleton.svelte';
    import Suspense from '@/components/suspense.svelte';
    import WhenShown from '@/components/when-shown.svelte';
    import TabBadge from './tab-badge.svelte';

    let {
        tab,
        badge,
        heading = false,
        eager = false,
        wait,
        resource,
        record,
        readOnly,
    }: {
        tab: RelationManagerTab;
        badge?: NavigationBadge;
        // Shows the manager under its own heading, rather than under its tab's.
        heading?: boolean;
        // Loads the table as it mounts, rather than once it shows.
        eager?: boolean;
        // While the open tab's URL is still being written.
        wait: boolean;
        resource: Resource;
        record: ResourceRecord;
        readOnly: boolean;
    } = $props();

    const id = $props.id();
</script>

{#snippet title()}
    <h2 {id} class="flex min-w-0 items-center gap-2 text-base font-semibold">
        {#if tab.icon}<Icon name={tab.icon} class="size-4 text-muted-foreground" />{/if}{tab.label}{#if badge}<TabBadge
                {badge}
            />{/if}
    </h2>
{/snippet}

{#snippet skeleton()}<TableSkeleton label={tab.label} heading={heading ? title : undefined} />{/snippet}

{#snippet body()}
    <WhenShown prop={managerProp(tab.name)} eager={eager && !wait} {wait} fallback={skeleton}>
        <Suspense fallback={skeleton}>
            <RelationManagerTable
                name={tab.name}
                owner={resource}
                {record}
                {readOnly}
                heading={heading ? title : undefined}
            />
        </Suspense>
    </WhenShown>
{/snippet}

{#if heading}
    <section aria-labelledby={id} class="min-w-0">{@render body()}</section>
{:else}
    {@render body()}
{/if}
