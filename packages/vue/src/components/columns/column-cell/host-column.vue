<script setup lang="ts">
import { cellState, type CustomColumn, type ResourceRecord } from '@halogenhq/core';
import { awaitsLazyState } from '@halogenhq/core/table';
import { computed } from 'vue';
import CellDescription from '@/components/columns/cell-description.vue';
import CellLink from '@/components/columns/cell-link.vue';
import { LazyPlaceholder } from '@/components/columns/placeholder';
import ValueTip from '@/components/columns/value-tip.vue';
import HostComponent from '@/components/host-component.vue';

const { column, value, record, description } = defineProps<{
    column: CustomColumn;
    value: unknown;
    record: ResourceRecord;
    description?: string;
}>();

const tooltip = computed(() => cellState(record, column.name)?.tooltip ?? column.tooltip);
</script>

<template>
    <LazyPlaceholder v-if="awaitsLazyState(column, record)" :label="column.label" />
    <CellDescription v-else :text="description">
        <CellLink>
            <template v-if="$slots.link" #link="scope"><slot name="link" v-bind="scope" /></template>
            <ValueTip :text="tooltip" in-link class="relative hit-area cursor-default text-start">
                <HostComponent :name="column.component" :props="{ column, props: column.props, value, record }" />
            </ValueTip>
        </CellLink>
    </CellDescription>
</template>
