<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
    import { Button } from '@/components/patterns/button';
    import { Section } from '@/components/patterns/section';
    import WhenShown from '@/components/when-shown.svelte';
    import { useTranslator } from '@/lib/i18n';
    import ActivityList from './activity-list.svelte';
    import TimelineLoading from './timeline-loading.svelte';

    // Loads as the section scrolls into view, and then a page at a time.
    let { url }: { url?: string | null } = $props();
    const t = useTranslator();
</script>

{#snippet all()}
    <Button variant="link" size="sm" class="-me-1.75">
        {#snippet render({ props, state, children })}
            <Link {...props} href={url ?? undefined}>{@render children?.(state)}</Link>
        {/snippet}
        {t('activity.view_all')}
        <ArrowRightIcon aria-hidden="true" data-icon="inline-end" class="rtl:rotate-180" />
    </Button>
{/snippet}

<Section title={t('activity.heading')} actions={url ? all : undefined}>
    <WhenShown prop="activity">
        {#snippet fallback()}<TimelineLoading />{/snippet}
        <ActivityList />
    </WhenShown>
</Section>
