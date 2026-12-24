<script setup lang="ts">
import type { ActivityPage } from '@halogenhq/core';
import { InfiniteScroll, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import EmptyState from '@/components/patterns/empty-state.vue';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';
import ActivityItem from './activity-item.vue';
import TimelineLoading from './timeline-loading.vue';

const t = useTranslator();
const writing = useIsWriting();
const page = usePage<{ activity?: ActivityPage | null }>();
const entries = computed(() => page.props.activity?.data ?? []);
</script>

<template>
    <EmptyState v-if="entries.length === 0" size="compact" :title="t('activity.empty')" title-as="p" />
    <!-- Pages through `activity` alone, leaving the page's address as it is. -->
    <InfiniteScroll v-else data="activity" as="ol" preserve-url only-next :manual="writing" class="flex flex-col">
        <ActivityItem v-for="entry in entries" :key="entry.id" :entry="entry" />
        <template #loading><TimelineLoading /></template>
    </InfiniteScroll>
</template>
