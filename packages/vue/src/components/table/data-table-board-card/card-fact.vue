<script setup lang="ts">
import { cellState, type Column, type ResourceRecord } from '@halogenhq/core';
import { computed } from 'vue';
import { isBlank } from '@/components/columns/placeholder';
import { Tip } from '@/components/patterns/tip';
import { CardCell, WITHOUT_TEXT } from '@/components/table/data-table-cards';
import { cn } from '@/lib/cn';
import CardDay from './card-day.vue';
import { isPlainDate, tipOf } from './facts';

const { column, record, labelled } = defineProps<{ column: Column; record: ResourceRecord; labelled: boolean }>();
const own = computed(() => cellState(record, column.name));
const value = computed(() => record[column.name]);
const day = computed(() =>
    !isBlank(value.value) && isPlainDate(column) && !own.value?.url && typeof value.value === 'string'
        ? { column, value: value.value }
        : undefined,
);
const tip = computed(() =>
    labelled || day.value || own.value?.peek || own.value?.tooltip ? undefined : tipOf(column, value.value),
);
</script>

<template>
    <!-- A day of the panel's own format is short, so the days of a column line up at its end, where one moves for the
         checkbox. -->
    <div
        :class="
            cn(
                'flex max-w-full min-w-0 gap-1',
                day &&
                    !labelled &&
                    'ms-auto text-muted-foreground transition-transform duration-100 pointer-fine:group-focus-within/card:-translate-x-6 pointer-fine:group-hover/card:-translate-x-6 pointer-fine:group-data-selecting/board:-translate-x-6 pointer-fine:group-focus-within/card:rtl:translate-x-6 pointer-fine:group-hover/card:rtl:translate-x-6 pointer-fine:group-data-selecting/board:rtl:translate-x-6',
                WITHOUT_TEXT.has(column.component) ? 'items-center' : 'items-baseline',
            )
        "
    >
        <dt :class="labelled ? 'shrink-0 text-muted-foreground' : 'sr-only'">{{ column.label }}</dt>
        <dd :data-column="column.name" class="flex min-w-0">
            <CardDay v-if="day" v-bind="day" :labelled="labelled" />
            <Tip v-else-if="tip" type="label" :text="tip">
                <template #render="{ props, children }">
                    <span class="flex min-w-0" v-bind="props"><component :is="children" /></span>
                </template>
                <CardCell :column="column" :record="record" truncate />
            </Tip>
            <CardCell v-else :column="column" :record="record" truncate />
        </dd>
    </div>
</template>
