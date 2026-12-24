<script lang="ts">
    import type { ActivityPage } from '@halogenhq/core';
    import { InfiniteScroll, usePage } from '@inertiajs/svelte';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { useIsWriting } from '@/lib/writes';
    import ActivityItem from './activity-item.svelte';
    import TimelineLoading from './timeline-loading.svelte';

    const t = useTranslator();
    const writing = useIsWriting();
    const page = usePage<{ activity?: ActivityPage | null }>();
    const entries = $derived(page.props.activity?.data ?? []);
</script>

{#if entries.length === 0}
    <EmptyState size="compact" title={t('activity.empty')} titleAs="p" />
{:else}
    <!-- Pages through `activity` alone, leaving the page's address as it is. -->
    <InfiniteScroll data="activity" as="ol" preserveUrl onlyNext manual={writing.current} class="flex flex-col">
        {#snippet loading()}<TimelineLoading />{/snippet}
        {#each entries as entry (entry.id)}<ActivityItem {entry} />{/each}
    </InfiniteScroll>
{/if}
