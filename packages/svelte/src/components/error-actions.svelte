<script lang="ts">
    import { navigationItems, type Panel, type SharedProps, type Translator } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import PanelLink from '@/components/panel-link.svelte';
    import { Button } from '@/components/patterns/button';
    import { cn } from '@/lib/cn';
    import { parentItem } from '@/lib/error-place';
    import { useTranslator } from '@/lib/i18n';

    // A page opened in a new tab has no way back, so a logged-in user also has a link to the page's list, such as Posts,
    // or to the panel's home, and a guest the login. A response without the panel has neither.
    let { isMember, loadFailed }: { isMember: boolean; loadFailed?: boolean } = $props();
    const page = usePage<Partial<SharedProps>>();
    const t = useTranslator();
    const panel = $derived(page.props.panel);
    const list = $derived(isMember ? parentItem(panel) : undefined);

    // The navigation's item that the panel's home leads to, such as a portal's drafts, the dashboard when the home is
    // the panel's own, or else the panel.
    function homeName({ homeUrl, homeLabel, navigation, brandName }: Panel, t: Translator) {
        if (homeUrl === undefined) return homeLabel ?? t('pages.dashboard.title');
        return navigationItems(navigation ?? []).find((item) => item.url === homeUrl)?.label ?? brandName;
    }
</script>

<div class={cn('flex flex-wrap gap-2', !isMember && 'justify-center')}>
    {#if window.history.length > 1}
        <Button variant="outline" onclick={() => window.history.back()}>{t('errors.actions.back')}</Button>
    {/if}
    {#if loadFailed}
        <Button onclick={() => window.location.reload()}>{t('errors.actions.reload')}</Button>
    {:else if panel && page.props.auth?.user}
        <Button>
            {#snippet render({ props })}
                <PanelLink {...props} href={list?.url ?? panel.homeUrl ?? (panel.path || '/')}>
                    {t('errors.actions.go_to', { label: list?.label ?? homeName(panel, t) })}
                </PanelLink>
            {/snippet}
        </Button>
    {:else if panel?.loginUrl}
        {@const { loginUrl } = panel}
        <Button>
            {#snippet render({ props })}<a {...props} href={loginUrl}>{t('errors.actions.login')}</a>{/snippet}
        </Button>
    {/if}
</div>
