<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import { useIsPanelUrl } from '@/lib/use-is-panel-url.svelte';

    let { url, newTab, children }: { url: string; newTab: boolean; children: Snippet } = $props();
    const isPanelUrl = useIsPanelUrl();

    const classes =
        'relative hit-area rounded-sm pointer-coarse:z-1 underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring';
</script>

{#if newTab}
    <a class={classes} href={url} target="_blank" rel="noopener noreferrer">{@render children()}</a>
{:else if isPanelUrl(url)}
    <Link class={classes} href={url}>{@render children()}</Link>
{:else}
    <a class={classes} href={url}>{@render children()}</a>
{/if}
