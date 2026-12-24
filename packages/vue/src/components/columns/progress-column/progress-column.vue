<script setup lang="ts">
import { cellState, type ProgressColumn, type ResourceRecord } from '@halogenhq/core';
import { ownMaxValue } from '@halogenhq/core/progress';
import CellDescription from '@/components/columns/cell-description.vue';
import CellLink from '@/components/columns/cell-link.vue';
import ProgressFigure from './progress-figure.vue';
import ValueTip from '@/components/columns/value-tip.vue';

const { column, value, record, description } = defineProps<{
    column: ProgressColumn;
    value: unknown;
    record: ResourceRecord;
    description?: string;
}>();
</script>

<template>
    <CellDescription :text="description">
        <CellLink>
            <template v-if="$slots.link" #link="scope"><slot name="link" v-bind="scope" /></template>
            <ValueTip
                :text="cellState(record, column.name)?.tooltip"
                :in-link="!!$slots.link"
                class="relative hit-area cursor-default text-start"
            >
                <ProgressFigure
                    :format="column"
                    :value="value"
                    :max="ownMaxValue(record, column.name) ?? column.maxValue"
                    :label="column.label"
                    :placeholder="column.placeholder"
                    class="w-16"
                />
            </ValueTip>
        </CellLink>
    </CellDescription>
</template>
