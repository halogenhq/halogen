<script setup lang="ts">
import { cellState, type IconColumn, type ResourceRecord } from '@halogenhq/core';
import { computed } from 'vue';
import IconValue from './icon-value.vue';
import { Placeholder } from '@/components/columns/placeholder';
import ValueTip from '@/components/columns/value-tip.vue';
import { cn } from '@/lib/cn';

// What the record's row carries for the cell (`cellState`) gives a single value an icon, a color or a tooltip of its
// own. Inside the row's link (`linked`), the icon itself shows the tooltip.
const { column, value, record, linked } = defineProps<{
    column: IconColumn;
    value: unknown;
    record: ResourceRecord;
    linked?: boolean;
}>();

const own = computed(() => cellState(record, column.name));
const items = computed(() => (Array.isArray(value) && !column.boolean ? value : null));
</script>

<template>
    <Placeholder v-if="items?.length === 0" />
    <span v-else-if="items" :class="cn('inline-flex items-center gap-1', column.wrap && 'flex-wrap')">
        <IconValue v-for="(item, index) in items" :key="index" :format="column" :value="item" />
    </span>
    <ValueTip v-else type="label" :text="own?.tooltip" :in-link="linked" class="inline-flex cursor-default">
        <IconValue :format="column" :value="value" :own="own" />
    </ValueTip>
</template>
