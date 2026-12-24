<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const EditableCell = lazyPart(() => import('@/components/columns/editable-cell.vue'));
</script>

<script setup lang="ts">
import { isBuiltinColumn, type Column, type ResourceRecord, type TextColumn } from '@halogenhq/core';
import { isCustomColumn } from '@halogenhq/core/table';
import { computed } from 'vue';
import CellLink from '@/components/columns/cell-link.vue';
import type { CellEdit } from '@/components/columns/cell-write';
import { ColorColumnCell } from '@/components/columns/color-column';
import HostColumnCell from './host-column.vue';
import { IconColumnCell } from '@/components/columns/icon-column';
import { ImageColumnCell } from '@/components/columns/image-column';
import PendingControl from './pending-control.vue';
import { ProgressColumnCell } from '@/components/columns/progress-column';
import { SparklineColumnCell } from '@/components/columns/sparkline-column';
import { cellDescription, TextColumnCell } from '@/components/columns/text-column';
import PartSuspense from '@/components/suspense.vue';

// The `link` slot wraps a text or a progress cell's value, which its description and buttons stay out of, and any other
// cell whole. A card draws its title's description itself, so its cell is `withoutDescription`.
const { column, value, record, edit, truncate, withoutDescription } = defineProps<{
    column: Column;
    value: unknown;
    record: ResourceRecord;
    // `null` where the user may not change the record.
    edit?: CellEdit | null;
    truncate?: boolean;
    withoutDescription?: boolean;
}>();

const custom = computed(() => (isCustomColumn(column) ? column : null));
const builtin = computed(() => (isBuiltinColumn(column) ? column : null));
// A column of a component that the renderer doesn't know shows its value as text.
const text = computed<TextColumn | null>(() => {
    if (builtin.value) return builtin.value.component === 'TextColumn' ? builtin.value : null;
    const { name, label, sortable, searchable, toggleable } = column;
    return { name, label, sortable, searchable, toggleable };
});
const description = computed(() =>
    withoutDescription || (!custom.value && !builtin.value) ? undefined : cellDescription(column, record),
);
const cell = computed(() => ({ value, record }));
</script>

<template>
    <HostColumnCell v-if="custom" :column="custom" v-bind="cell" :description="description">
        <template v-if="$slots.link" #link="scope"><slot name="link" v-bind="scope" /></template>
    </HostColumnCell>
    <TextColumnCell v-else-if="text" :column="text" v-bind="cell" :truncate="truncate" :description="description">
        <template v-if="$slots.link" #link="scope"><slot name="link" v-bind="scope" /></template>
    </TextColumnCell>
    <ProgressColumnCell
        v-else-if="builtin?.component === 'ProgressColumn'"
        :column="builtin"
        v-bind="cell"
        :description="description"
    >
        <template v-if="$slots.link" #link="scope"><slot name="link" v-bind="scope" /></template>
    </ProgressColumnCell>
    <!-- The controls load with the first table that edits its cells. -->
    <PartSuspense
        v-else-if="
            builtin?.component === 'ToggleColumn' ||
            builtin?.component === 'CheckboxColumn' ||
            builtin?.component === 'SelectColumn' ||
            builtin?.component === 'TextInputColumn'
        "
    >
        <EditableCell :column="builtin" v-bind="cell" :edit="edit" />
        <template #fallback><PendingControl :column="builtin" v-bind="cell" :editable="!!edit" /></template>
    </PartSuspense>
    <CellLink v-else-if="builtin">
        <template v-if="$slots.link" #link="scope"><slot name="link" v-bind="scope" /></template>
        <IconColumnCell
            v-if="builtin.component === 'IconColumn'"
            :column="builtin"
            v-bind="cell"
            :linked="!!$slots.link"
        />
        <ImageColumnCell v-else-if="builtin.component === 'ImageColumn'" :column="builtin" v-bind="cell" />
        <SparklineColumnCell v-else-if="builtin.component === 'SparklineColumn'" :column="builtin" v-bind="cell" />
        <ColorColumnCell v-else-if="builtin.component === 'ColorColumn'" :column="builtin" v-bind="cell" />
    </CellLink>
</template>
