<script setup lang="ts">
import { formatDate, formatDay } from '@halogenhq/core/formatted-date';
import type { PlainColumn } from '@halogenhq/core/table';
import { computed } from 'vue';
import { Tip } from '@/components/patterns/tip';
import { CardCell } from '@/components/table/data-table-cards';
import { useFormattingLocale, useTimeZone } from '@/lib/format';

const { column, value, labelled } = defineProps<{ column: PlainColumn; value: string; labelled: boolean }>();
const locale = useFormattingLocale();
const panelZone = useTimeZone();
const zone = computed(() => ({ locale: locale.value, timeZone: column.timezone ?? panelZone.value }));
const day = computed(() => formatDay(value, zone.value));
const full = computed(() => {
    const own = day.value?.full ?? '';
    const more = column.dateTooltip && formatDate(value, { ...zone.value, format: column.dateTooltip })?.text;
    const said = more && more !== own ? `${own} · ${more}` : own;
    return labelled ? said : `${column.label}: ${said}`;
});
</script>

<template>
    <CardCell v-if="!day" :column="column" :record="{ [column.name]: value }" truncate />
    <Tip v-else type="label" :text="full">
        <template #render="{ props, children }">
            <span class="cursor-default" v-bind="props"><component :is="children" /></span>
        </template>
        <!-- A finger opens no tooltip, so a screen reader reads the whole date. -->
        <time data-allow-mismatch="text" :datetime="day.machine">
            <span aria-hidden="true">{{ day.text }}</span>
            <span class="sr-only">{{ day.full }}</span>
        </time>
    </Tip>
</template>
