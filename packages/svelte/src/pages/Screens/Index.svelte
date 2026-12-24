<script module lang="ts">
    import { translator, type ScreensIndexProps, type SharedProps } from '@halogenhq/core';
    import AppLayout from '@/layouts/app-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = (props: ScreensIndexProps & SharedProps): PageLayout => [
        AppLayout,
        { title: translator(props)('screens.title') },
    ];
</script>

<script lang="ts">
    import LayoutDashboardIcon from '@lucide/svelte/icons/layout-dashboard';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import SavedScreens from '@/components/saved-screens.svelte';
    import { useTranslator } from '@/lib/i18n';

    // The user's screens, then those that others share, as the server orders them.
    let { screens }: ScreensIndexProps = $props();
    const t = useTranslator();
    const own = $derived(screens.filter((screen) => screen.isOwn));
    const others = $derived(screens.filter((screen) => !screen.isOwn));
</script>

{#if screens.length === 0}
    <EmptyState title={t('screens.empty')} description={t('screens.empty_description')}>
        {#snippet icon()}<LayoutDashboardIcon aria-hidden="true" />{/snippet}
    </EmptyState>
{:else}
    <div class="flex flex-col gap-3 sm:gap-5">
        {#if own.length > 0}<SavedScreens screens={own} />{/if}
        {#if others.length > 0}
            <section aria-labelledby="halogen-shared-screens" class="flex flex-col gap-3">
                <h2 id="halogen-shared-screens" class="text-base font-medium">{t('screens.shared_with_you')}</h2>
                <SavedScreens screens={others} />
            </section>
        {/if}
    </div>
{/if}
