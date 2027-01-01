<script lang="ts">
    import type { RowTarget } from '@halogenhq/core/table';
    import { config, Link } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import { useIsPanelUrl } from '@/lib/use-is-panel-url.svelte';
    import { useNavigation } from '@/lib/use-row-navigation.svelte';

    // Out of the tab order where the row takes the focus. A panel link prefetches on mousedown, which a pointer sweeping
    // across the rows never starts; any other may lead to a page that isn't Inertia's, so it is a plain link.
    let { target, focusable, children }: { target: RowTarget; focusable: boolean; children: Snippet } = $props();
    const isPanelUrl = useIsPanelUrl();
    useNavigation('links');
    const link = $derived({ tabindex: focusable ? undefined : -1, 'data-row-link': '' });
</script>

{#if !isPanelUrl(target.url)}
    <a href={target.url} {...link}>{@render children()}</a>
{:else if target.only}
    <Link href={target.url} only={target.only} preserveState preserveScroll {...link}>{@render children()}</Link>
{:else}
    <!-- A click prefetch expires immediately by default. A second press would fetch the same edit page again and could
         replace the form just as its user saves it. Keep it until the usual expiry or a tagged write. -->
    <Link
        href={target.url}
        prefetch="click"
        cacheFor={config.get('prefetch.cacheFor')}
        cacheTags={target.cacheTags}
        {...link}
    >
        {@render children()}
    </Link>
{/if}
