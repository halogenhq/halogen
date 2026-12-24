<script setup lang="ts">
import type { Column, ColumnSummaries } from '@halogenhq/core';
import { computed, type HTMLAttributes } from 'vue';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useSummaryTexts } from './summaries';
import SummaryValue from './summary-value.vue';

// No header names a value's column here, so a summary that its kind's word heads takes its column's label too.
const {
    columns,
    values,
    class: className,
} = defineProps<{ columns: Column[]; values: ColumnSummaries | undefined; class?: HTMLAttributes['class'] }>();
const t = useTranslator();
const textsOf = useSummaryTexts();
const items = computed(() =>
    columns.flatMap((column) =>
        textsOf(column, values).map((text) => ({
            column,
            text,
            term: text.named ? text.label : t('table.summary.column', { column: column.label, summary: text.label }),
        })),
    ),
);
</script>

<template>
    <dl :class="cn('ms-auto flex min-w-0 flex-wrap items-baseline justify-end gap-x-3 gap-y-0.5', className)">
        <div
            v-for="{ column, text, term } in items"
            :key="`${column.name}.${text.key}`"
            class="flex min-w-0 items-baseline gap-1"
        >
            <dt class="shrink-0 text-muted-foreground">{{ term }}</dt>
            <dd :data-column="column.name" :class="cn('font-medium tabular-nums', !values && 'flex')">
                <SummaryValue v-if="values" :column="column" :text="text" />
                <Skeleton v-else aria-hidden="true" class="h-4 w-16" />
            </dd>
        </div>
    </dl>
</template>
