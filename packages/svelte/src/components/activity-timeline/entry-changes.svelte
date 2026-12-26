<script lang="ts">
    import type { ActivityEntry } from '@halogenhq/core';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { useTranslator } from '@/lib/i18n';
    import ActivityChanges from './activity-changes.svelte';

    // What a row of the activity log expands to.
    let { entry }: { entry: ActivityEntry } = $props();
    const t = useTranslator();
</script>

<div class="px-4 py-3 group-data-[slot=item]/card:px-0 group-data-[slot=item]/card:pb-1">
    {#if entry.changes.length > 0}
        <ActivityChanges changes={entry.changes} />
    {:else}
        <EmptyState size="compact" title={t('activity.no_changes')} titleAs="p" />
    {/if}
</div>
