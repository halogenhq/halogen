<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';

    // A value that leads to the list of the records behind it.
    let { url, children }: { url: string | null | undefined; children: Snippet } = $props();
</script>

{#if url}
    <Link
        class="relative hit-area rounded-sm underline underline-offset-4 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        href={url}
    >
        {@render children()}
    </Link>
{:else}
    {@render children()}
{/if}
