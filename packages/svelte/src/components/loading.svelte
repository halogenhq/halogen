<script lang="ts">
    import type { Snippet } from 'svelte';
    import { useLoading } from '@/lib/loading';

    // In a boundary's fallback, and beside anything else that waits for its code outside a boundary.
    let { children }: { children?: Snippet } = $props();
    useLoading();
</script>

{@render children?.()}
