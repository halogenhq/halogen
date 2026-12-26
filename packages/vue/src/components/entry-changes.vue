<script setup lang="ts">
import type { ActivityEntry } from '@halogenhq/core';
import { ActivityChanges } from '@/components/activity-timeline';
import EmptyState from '@/components/patterns/empty-state.vue';
import { useTranslator } from '@/lib/i18n';

defineProps<{ entry: ActivityEntry }>();
const t = useTranslator();
</script>

<template>
    <div class="px-4 py-3 group-data-[slot=item]/card:px-0 group-data-[slot=item]/card:pb-1">
        <ActivityChanges v-if="entry.changes.length > 0" :changes="entry.changes" />
        <EmptyState v-else size="compact" :title="t('activity.no_changes')" title-as="p" />
    </div>
</template>
