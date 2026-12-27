<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const HeaderTooltip = lazyPart(() => import('@/components/table/data-table-header-tooltip.vue'));
</script>

<script setup lang="ts">
import type { ResourceRecord } from '@halogenhq/core';
import {
    ariaSort,
    columnClass,
    isSelecting,
    SELECT,
    underGroupClass,
    CELL,
    cellStyles,
    HEAD_SURFACE,
    SELECT_CELL,
} from '@halogenhq/core/table';
import { FlexRender, type Header } from '@tanstack/vue-table';
import { computed, inject } from 'vue';
import { Button } from '@/components/patterns/button';
import PartSuspense from '@/components/suspense.vue';
import { FixedWidth, SortIcon, useRows } from '@/components/table/data-table-cells';
import { SELECTION_PLACE } from '@/components/table/selection-place';
import { TableHead } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import type { ListFeatures } from '@/lib/table-features';
import type { CellLayout } from './cell-layout';

const { header, layout, levels, rowSpan, grouped, isFirst } = defineProps<{
    header: Header<ListFeatures, ResourceRecord, unknown>;
    layout: CellLayout;
    // How many columns sort the list.
    levels: number;
    rowSpan?: number;
    // Whether a row of groups stands above the names.
    grouped: boolean;
    isFirst: boolean;
}>();
const rows = useRows();
const bar = inject(SELECTION_PLACE);

const column = computed(() => layout.schemaColumns.get(header.column.id));
const styles = computed(() => cellStyles(layout));
const direction = computed(() => header.column.getIsSorted());
const sorts = computed(() => header.column.getCanSort());
const isEnd = computed(() => column.value?.alignment === 'end');
// The levels of a sort by more than one, for the eye: ARIA gives `aria-sort` to the first's header alone.
const level = computed(() => (direction.value && levels > 1 ? header.column.getSortIndex() + 1 : null));
// The selection bar covers the columns' names, which still head their cells for assistive technology, so the focus skips
// their controls meanwhile.
const tabIndex = computed(() => (bar?.shows() && isSelecting(rows.selected) ? -1 : undefined));
</script>

<template>
    <TableHead
        :rowspan="rowSpan"
        :data-column="column ? header.column.id : undefined"
        :data-select-head="header.column.id === SELECT ? '' : undefined"
        v-bind="styles.pinnedProps(header.column)"
        :class="
            cn(
                CELL,
                'text-muted-foreground',
                HEAD_SURFACE,
                grouped && 'h-8',
                header.column.id === SELECT ? SELECT_CELL : columnClass(column),
                grouped && !rowSpan && !isFirst && underGroupClass(column),
                column?.wrapHeader && 'whitespace-normal',
                styles.pinnedClass(header.column, 'z-4', ''),
            )
        "
        :style="styles.cellStyle(header.column)"
        :aria-sort="
            sorts || header.column.getSortIndex() === 0
                ? ariaSort(header.column.getSortIndex() === 0 && direction)
                : undefined
        "
    >
        <FixedWidth :width="column && styles.fixedWidth(header.column)">
            <!-- The button's margin takes back its padding and border, so its label lines up with the cells below, and
                     the two stay within the cell's own padding, so that neighbours never overlap. An end-aligned label ends
                     the button, its arrows before it, so it lines up with the values' end whether the arrows show or not. A
                     tooltip's button after it ends the cell instead. -->
            <Button
                v-if="!header.isPlaceholder && sorts"
                :tabindex="tabIndex"
                variant="ghost"
                :class="
                    cn(
                        'px-1.5 pointer-coarse:focus-visible:ring-inset',
                        isEnd ? 'flex-row-reverse text-end' : '-ms-1.75 text-start',
                        isEnd && !column?.headerTooltip && '-me-1.75',
                        column?.wrapHeader && 'h-auto min-h-8 whitespace-normal',
                        direction && 'text-foreground',
                    )
                "
                @click="(event: MouseEvent) => header.column.getToggleSortingHandler()?.(event)"
            >
                <FlexRender :header="header" />
                <SortIcon :direction="direction" />
                <span v-if="level" aria-hidden="true" class="text-xs text-muted-foreground tabular-nums">{{
                    level
                }}</span>
            </Button>
            <!-- The list's own order may start with a column that the user can't sort by. -->
            <span
                v-else-if="!header.isPlaceholder && direction"
                :class="
                    cn('inline-flex items-center gap-1.5 text-foreground [&_svg]:size-4', isEnd && 'flex-row-reverse')
                "
            >
                <FlexRender :header="header" />
                <SortIcon :direction="direction" />
                <span v-if="level" aria-hidden="true" class="text-xs text-muted-foreground tabular-nums">{{
                    level
                }}</span>
            </span>
            <FlexRender v-else-if="!header.isPlaceholder" :header="header" />
            <PartSuspense v-if="column?.headerTooltip">
                <HeaderTooltip :text="column.headerTooltip" :tab-index="tabIndex" />
                <template #fallback><span class="ms-1 inline-block size-3.5 align-middle" /></template>
                <template #failed />
            </PartSuspense>
        </FixedWidth>
    </TableHead>
</template>
