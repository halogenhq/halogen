<script lang="ts">
    import { PartLoadError } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import ErrorBoundary from '@/components/error-boundary.svelte';
    import PartFailed from '@/components/part-failed.svelte';

    // A part whose code didn't load. Any other error goes on to the page's boundary.
    let { children, failed }: { children: Snippet; failed?: Snippet } = $props();
    const passes = (error: unknown) => !(error instanceof PartLoadError);
</script>

<ErrorBoundary {passes} {children}>
    {#snippet fallback(retry)}
        {#if failed}{@render failed()}{:else}<PartFailed {retry} />{/if}
    {/snippet}
</ErrorBoundary>
