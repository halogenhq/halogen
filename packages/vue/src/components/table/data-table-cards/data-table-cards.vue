<script setup lang="ts">
import type { Column, ColumnLayout, ResponsiveCount } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { GridLayout } from '@/components/fields/grid';
import type { RowState } from '@/components/table/data-table-cells';
import { cn } from '@/lib/cn';
import RecordCard from './record-card.vue';

const ONE_COLUMN: ResponsiveCount = { default: 1 };

const { isLines = false } = defineProps<{
    label: string;
    cards: RowState[];
    grid?: ResponsiveCount | null;
    loading: boolean;
    // Lines of the list's own card, which rules part, rather than a box each.
    isLines?: boolean;
    columns: Column[];
    // Without one, the columns take their places on the card.
    layout: ColumnLayout[] | undefined;
    // Titles a card whose columns name no title.
    linkColumn: string | undefined;
    // Whether the cards take checkboxes, whose room a card that can't be selected keeps.
    selectable: boolean;
    // A line of its title and its badge, as an answer lists what it found. Without a badge it keeps its facts.
    isBrief?: boolean;
}>();
</script>

<template>
    <GridLayout
        :columns="gridColumns(grid ?? ONE_COLUMN)"
        role="list"
        :aria-label="label"
        :aria-busy="loading"
        :class="cn(isLines ? 'gap-0' : 'gap-2', loading && 'opacity-60 transition-opacity duration-100')"
    >
        <RecordCard
            v-for="state in cards"
            :key="state.key"
            :state="state"
            :columns="columns"
            :layout="layout"
            :link-column="linkColumn"
            :selectable="selectable"
            :is-line="isLines"
            :is-brief="isBrief"
        />
    </GridLayout>
</template>
