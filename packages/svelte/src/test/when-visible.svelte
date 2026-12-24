<script lang="ts">
    import type { Snippet } from 'svelte';

    // Inertia's `<WhenVisible>` loads its prop once it scrolls into view, which a page without a server never does.
    let { fallback }: { fallback?: Snippet } = $props();
</script>

{@render fallback?.()}
