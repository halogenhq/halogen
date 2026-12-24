<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import type { ComponentProps } from 'svelte';
    import { useIsPanelUrl } from '@/lib/use-is-panel-url.svelte';

    // A page of the panel opens with an Inertia visit.
    let {
        url,
        newTab,
        children,
        ...props
    }: Omit<ComponentProps<typeof Link>, 'href' | 'class'> & { url: string; newTab: boolean } = $props();
    const isPanelUrl = useIsPanelUrl();
    const classes = 'block min-w-0 underline underline-offset-4 [&_p]:text-primary-text';
</script>

{#if newTab}
    <a {...props} href={url} target="_blank" rel="noopener noreferrer" class={classes}>{@render children?.()}</a>
{:else if isPanelUrl(url)}
    <Link {...props} href={url} class={classes}>{@render children?.()}</Link>
{:else}
    <a {...props} href={url} class={classes}>{@render children?.()}</a>
{/if}
