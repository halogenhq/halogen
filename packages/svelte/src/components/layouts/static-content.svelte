<script lang="ts">
    import type { StaticContent } from '@halogenhq/core';
    import CalloutView from '@/components/layouts/callout.svelte';
    import { EmptyStateView, IconView, ImageView, TextView, UnorderedListView } from '@/components/layouts/content';

    let { component }: { component: StaticContent } = $props();
</script>

{#if component.component === 'Callout'}
    <CalloutView {component} />
{:else if component.component === 'EmptyState'}
    <EmptyStateView {component} />
{:else if component.component === 'Text'}
    <TextView {component} />
{:else if component.component === 'Icon'}
    <IconView {component} />
{:else if component.component === 'Image'}
    <ImageView {component} />
{:else}
    <UnorderedListView {component} />
{/if}
