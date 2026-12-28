<script lang="ts">
    import type { Snippet } from 'svelte';

    // Inertia's `<WhenVisible>` loads its prop once it scrolls into view, which a page without a server never does. The
    // mark says which one.
    let { data, fallback }: { data: string; fallback?: Snippet } = $props();
</script>

<div data-loads={data}></div>
{@render fallback?.()}
