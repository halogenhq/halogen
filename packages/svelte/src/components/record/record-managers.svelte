<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const RelationManagers = lazyPart(chunks.relationManagers, 'RelationManagers');
</script>

<script lang="ts">
    import type { Resource, ResourceRecord, ResourcesEditProps } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import TableSkeleton from '@/components/relation-managers/manager-skeleton.svelte';
    import { RenderHook } from '@/components/render-hook';
    import Suspense from '@/components/suspense.svelte';
    import { useTranslator } from '@/lib/i18n';

    // A record page's relation managers, whose tabs follow the record's own tab, which shows `content`, where the
    // resource combines them.
    let {
        tabs,
        resource,
        record,
        readOnly = false,
        content,
    }: {
        tabs: ResourcesEditProps['relationManagers'];
        resource: Resource;
        record: ResourceRecord;
        readOnly?: boolean;
        content?: Snippet;
    } = $props();
    const t = useTranslator();
</script>

{#if tabs.length > 0}
    <RenderHook hook="relationManagerBefore" />
    <Suspense>
        {#snippet fallback()}
            <!-- Until the tabs' code arrives, a combined page shows its own tab alone, and another the first relation's
            table loading in its place. -->
            {#if content}{@render content()}{:else}<TableSkeleton label={tabs[0].label} />{/if}
        {/snippet}
        <RelationManagers
            {tabs}
            {resource}
            {record}
            {readOnly}
            content={content && { label: t(readOnly ? 'actions.view' : 'actions.edit'), children: content }}
        />
    </Suspense>
    <RenderHook hook="relationManagerAfter" />
{/if}
