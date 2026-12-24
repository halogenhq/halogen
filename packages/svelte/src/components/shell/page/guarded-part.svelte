<script lang="ts">
    import type { Snippet } from 'svelte';
    import ErrorBoundary from '@/components/error-boundary.svelte';
    import PartFailed from '@/components/part-failed.svelte';

    // What a page gives the layout, which goes on when the part fails as it draws.
    let { part, resetKey }: { part: Snippet; resetKey: string } = $props();
</script>

<ErrorBoundary {resetKey} children={part}>
    {#snippet fallback(retry)}<PartFailed {retry} />{/snippet}
</ErrorBoundary>
