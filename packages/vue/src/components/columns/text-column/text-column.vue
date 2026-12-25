<script setup lang="ts">
import { cellState, splitList, type ResourceRecord, type TextColumn } from '@halogenhq/core';
import { awaitsLazyState, forValue, isBlank, valueText } from '@halogenhq/core/table';
import { CopyIcon } from '@lucide/vue';
import { computed } from 'vue';
import CellLink from '@/components/columns/cell-link.vue';
import { LazyPlaceholder, Placeholder } from '@/components/columns/placeholder';
import TextBlock from './text-block.vue';
import Icon from '@/components/icon.vue';
import { Button } from '@/components/patterns/button';
import { copyText } from '@/lib/clipboard';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const {
    column,
    value,
    record,
    truncate = false,
    description,
} = defineProps<{
    column: TextColumn;
    value: unknown;
    record: ResourceRecord;
    // Keeps the value and its description to one line each, as a table's title does.
    truncate?: boolean;
    description?: string;
}>();

const t = useTranslator();

const state = computed(() => (isBlank(value) ? column.default : value));
const items = computed(() => {
    if (typeof state.value === 'string' && column.separator) return splitList(state.value, column.separator);
    return Array.isArray(state.value) ? state.value : [state.value];
});
const iconOf = (item: unknown) => forValue(column.icons, item)?.icon;
const one = computed(() => items.value.length === 1);
const icon = computed(
    () => cellState(record, column.name)?.icon ?? (one.value ? iconOf(items.value[0]) : undefined) ?? column.icon,
);
// A badge holds the icon of its value.
const inBadge = computed(() => !!column.badge && one.value);
const block = computed(() => ({
    column,
    record,
    state: state.value,
    items: items.value,
    iconOf: one.value ? () => icon.value : iconOf,
    truncate,
    description,
}));
</script>

<template>
    <LazyPlaceholder v-if="awaitsLazyState(column, record)" :label="column.label" />
    <CellLink v-else-if="isBlank(state)">
        <template v-if="$slots.link" #link="scope"><slot name="link" v-bind="scope" /></template>
        <Placeholder :text="column.placeholder" />
    </CellLink>
    <span v-else :class="cn('inline-flex items-center gap-1.5', truncate && 'max-w-full')">
        <!-- The text sets the value's baseline, which the icon before it would set at its bottom edge. -->
        <span v-if="icon && !inBadge" :class="cn('inline-flex items-baseline gap-1.5', truncate && 'min-w-0')">
            <Icon :name="icon" class="size-4 shrink-0 self-center text-muted-foreground" aria-hidden="true" />
            <TextBlock v-bind="block">
                <template v-if="$slots.link" #link="scope"><slot name="link" v-bind="scope" /></template>
            </TextBlock>
        </span>
        <TextBlock v-else v-bind="block">
            <template v-if="$slots.link" #link="scope"><slot name="link" v-bind="scope" /></template>
        </TextBlock>
        <Button
            v-if="column.copyable"
            variant="ghost"
            size="icon-xs"
            :aria-label="t('table.copy', { label: column.label })"
            @click="copyText(items.map(valueText).join(', '), t)"
        >
            <CopyIcon />
        </Button>
    </span>
</template>
