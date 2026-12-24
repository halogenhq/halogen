<script module lang="ts">
    import type { CustomPageProps, SharedProps } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import Suspense from '@/components/suspense.svelte';
    import { hostLayout } from '@/lib/host-layout';
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';
    import HostActions from './host-actions.svelte';

    export { hostActions };

    // The shell draws no action of its own.
    const PageHeaderActions = lazyPart(chunks.headerActions, 'PageHeaderActions');
</script>

<script lang="ts">
    // The page's own actions, then those that the server gives it.
    const page = usePage();
    const props = $derived(page.props as unknown as CustomPageProps<unknown> & SharedProps);
    const own = $derived(hostLayout(page.component)?.(props).actions);
</script>

{#snippet hostActions()}<HostActions />{/snippet}

{@render own?.()}
{#if props.headerActions?.length}
    <Suspense><PageHeaderActions actions={props.headerActions} states={props.actionStates ?? {}} /></Suspense>
{/if}
