<script lang="ts">
    import type { Snippet } from 'svelte';
    import { page } from './page.svelte';

    // Inertia's `<Deferred>` on a page without a server, which has its deferred props from the start or never.
    let { data, children, fallback }: { data: string | string[]; children?: Snippet; fallback?: Snippet } = $props();
    const isLoaded = $derived(
        [data].flat().every((name) => (page.props as Record<string, unknown>)[name] !== undefined),
    );
</script>

{#if isLoaded}{@render children?.()}{:else}{@render fallback?.()}{/if}
