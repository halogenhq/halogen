<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // Loaded with the first host page in a cluster.
    const SubNavigation = lazyPart(() => import('@/components/sub-navigation.svelte'), 'SubNavigation');
</script>

<script lang="ts">
    import type { CustomPageProps } from '@halogenhq/core';
    import { setLayoutProps } from '@inertiajs/svelte';
    import type { Component } from 'svelte';
    import HostBoundary from '@/components/host-boundary.svelte';
    import HostElement from '@/components/host-element.svelte';
    import Suspense from '@/components/suspense.svelte';

    // A host's page, which is `Page`, or the custom element that a module registers under `name`.
    let {
        name,
        Page,
        props,
    }: {
        name: string;
        Page?: Component<CustomPageProps<unknown>>;
        props: CustomPageProps<unknown>;
    } = $props();
</script>

{#snippet content()}
    {#if Page}
        <Page {...props} />
    {:else}
        {const { title, maxContentWidth, props: own } = $derived(props)}
        <HostBoundary {name}>
            <HostElement {name} props={{ title, maxContentWidth, props: own }} onLayout={setLayoutProps} />
        </HostBoundary>
    {/if}
{/snippet}

{#if props.subNavigation?.length}
    <Suspense><SubNavigation items={props.subNavigation} children={content} /></Suspense>
{:else}
    {@render content()}
{/if}
