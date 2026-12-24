<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const WidgetSelect = lazyPart(chunks.widgetSelect);
</script>

<script setup lang="ts">
import type { StatRange } from '@halogenhq/core';
import { statRangeMessage } from '@halogenhq/core/chart';
import { computed } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';
import type { WidgetReload } from '@/components/widgets/widget-reload';
import { useTranslator } from '@/lib/i18n';

const { ranges } = defineProps<{
    label: string;
    range: StatRange;
    ranges: StatRange[];
    reload: WidgetReload;
}>();

const t = useTranslator();
const items = computed(() =>
    ranges.map((range) => {
        const message = statRangeMessage(range);
        return { value: range, label: message ? t(message.key, message.replacements) : range };
    }),
);
</script>

<template>
    <PartSuspense>
        <WidgetSelect
            quiet
            :label="t('widgets.stats.range', { label })"
            :reload="reload"
            query-key="range"
            :value="range"
            :items="items"
        />
        <template #fallback><Skeleton class="h-7 w-28" /></template>
    </PartSuspense>
</template>
