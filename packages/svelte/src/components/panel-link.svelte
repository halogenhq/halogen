<script lang="ts">
    import { rememberedUrl, subscribeToRememberedQueries } from '@halogenhq/core';
    import { Link } from '@inertiajs/svelte';
    import type { ComponentProps } from 'svelte';
    import { useAuth, usePanel } from '@/lib/panel-context.svelte';
    import { useIsHydrated } from '@/lib/use-hydrated.svelte';
    import { useIsPanelUrl } from '@/lib/use-is-panel-url.svelte';

    // A link to a page of the panel, which opens a list or a dashboard on the query that the user left it with, so that
    // the click and the prefetch on hover ask for the right page at once. The host may name an address outside the
    // panel, as for its home, which no visit can follow.
    let {
        href,
        prefetch,
        cacheTags,
        children,
        ...props
    }: Omit<ComponentProps<typeof Link>, 'href'> & { href: string } = $props();
    const auth = useAuth();
    const panel = usePanel();
    const hydrated = useIsHydrated();
    const isPanelUrl = useIsPanelUrl();
    let changes = $state(0);
    $effect(() => subscribeToRememberedQueries(() => (changes += 1)));
    const url = $derived.by(() => {
        void changes;
        return hydrated.current ? rememberedUrl({ auth: auth.current, panel: panel.current }, href) : href;
    });
</script>

{#if isPanelUrl(href)}
    <Link {...props} href={url} {prefetch} {cacheTags}>
        {@render children?.()}
    </Link>
{:else}
    <a {...props} {href}>{@render children?.()}</a>
{/if}
