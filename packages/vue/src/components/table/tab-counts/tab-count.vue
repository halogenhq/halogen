<script setup lang="ts">
import { colorClass, type TableTab } from '@halogenhq/core';
import { cappedCount } from '@halogenhq/core/table';
import { computed, inject } from 'vue';
import { TAB_COUNTS } from '@/components/table/late-props';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// Nothing to count is quiet, and a status colour marks records that wait.
const { tab, countLimit } = defineProps<{ tab: TableTab; countLimit?: number | null }>();
const t = useTranslator();
const counts = inject(TAB_COUNTS, () => undefined);
const count = computed(() => counts()?.[tab.name]);
const capped = computed(() => (count.value === undefined ? null : cappedCount(count.value, countLimit)));
</script>

<template>
    <Skeleton v-if="count === undefined" aria-hidden="true" class="h-7 w-10" />
    <span
        v-else
        :class="
            cn(
                'text-2xl/7 tabular-nums @5xl/band:text-[1.75rem]/8',
                count === 0
                    ? 'font-medium text-muted-foreground'
                    : cn('font-semibold tracking-tight', tab.badgeColor && colorClass(tab.badgeColor, 'text')),
            )
        "
        >{{ capped === null ? count : t('table.tabs.capped_count', { count: capped }) }}</span
    >
</template>
