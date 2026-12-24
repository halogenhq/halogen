<script lang="ts">
import type { Alignment, Component } from '@halogenhq/core';

const STACKED = '@max-xl/rows:max-w-full @max-xl/rows:p-0';

const CONTROL_ROW = 'flex h-8 items-center';

// A text is aligned within its input, and a toggle or a checkbox within the cell. Stacked, each follows its label.
const CELL_ALIGNMENTS: Record<Alignment, string> = {
    start: '',
    center: '@xl/rows:text-center @xl/rows:[&_input]:text-center @xl/rows:[&_[data-orientation=horizontal]]:justify-center @xl/rows:[&_[data-slot=field-content]]:flex-none',
    end: '@xl/rows:text-end @xl/rows:[&_input]:text-end @xl/rows:[&_[data-orientation=horizontal]]:justify-end @xl/rows:[&_[data-slot=field-content]]:flex-none',
};

// The column's header shows the component's label, and screen readers hear it.
function inCell(component: Component): Component {
    return { ...component, hiddenLabel: true } as Component;
}
</script>

<script setup lang="ts">
import { errorId } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { computed } from 'vue';
import { RequiredMark } from '@/components/fields/field-label';
import { ListItem } from '@/components/fields/item-list';
import { SortableHandle } from '@/components/fields/sortable';
import GridItems from '@/components/form/form-items/grid-items.vue';
import { FieldError } from '@/components/ui/field';
import { TableCell, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import { useRow, type RowProps } from './row';
import RowActions from './row-actions.vue';

// A cell holds one of the item's components, across the whole cell. The handle and the actions sit in a box of the
// inputs' height, at their top, on their middle. Where the table is too narrow for its columns, a row's cells wrap, each
// under its column's label, and the handle and the actions take the line over them.
const props = defineProps<RowProps>();
const { item, error, heading, context: inner } = useRow(props);
const cells = computed(() =>
    props.component.children.map((child, index) => ({
        components: [inCell(child)],
        column: props.component.table?.[index],
    })),
);
const y = computed(() => (props.component.compact ? 'py-1' : 'py-2'));
const COLUMNS = gridColumns({});
</script>

<template>
    <ListItem :value="itemKey" :sortable="instructions !== undefined">
        <template #render="row">
            <TableRow
                v-bind="row.props"
                class="@max-xl/rows:relative @max-xl/rows:flex @max-xl/rows:flex-wrap @max-xl/rows:items-end @max-xl/rows:gap-x-2 @max-xl/rows:gap-y-3 @max-xl/rows:p-3"
            >
                <component :is="row.children" />
            </TableRow>
        </template>
        <TableCell
            v-if="instructions"
            :class="
                cn(
                    'w-0 pe-0 align-top @max-xl/rows:absolute @max-xl/rows:start-3 @max-xl/rows:top-3 @max-xl/rows:w-auto',
                    y,
                    STACKED,
                )
            "
        >
            <div :class="CONTROL_ROW">
                <SortableHandle :value="itemKey" :label="heading" :instructions="instructions" />
            </div>
        </TableCell>
        <TableCell
            v-for="({ components, column }, index) in cells"
            :key="index"
            :class="
                cn(
                    'align-top',
                    component.compact ? 'p-1' : 'px-2 py-2',
                    CELL_ALIGNMENTS[column?.alignment ?? 'start'],
                    STACKED,
                    column?.width ? '@max-xl/rows:w-(--column-width)' : '@max-xl/rows:min-w-56 @max-xl/rows:flex-1',
                )
            "
            :style="{ '--column-width': column?.width ?? undefined }"
        >
            <!-- Screen readers hear the field's own. -->
            <span
                v-if="column && !column.hiddenHeaderLabel"
                aria-hidden="true"
                class="mb-1.5 hidden text-start text-sm font-medium @max-xl/rows:block"
                >{{ column.label }}<RequiredMark v-if="column.required"
            /></span>
            <GridItems :components="components" :columns="COLUMNS" :context="inner" />
        </TableCell>
        <TableCell
            :class="
                cn(
                    'w-0 ps-0 align-top @max-xl/rows:-order-1 @max-xl/rows:w-full',
                    !instructions && '@max-xl/rows:has-[>:only-child:empty]:hidden',
                    y,
                    STACKED,
                )
            "
        >
            <div :class="cn(CONTROL_ROW, 'justify-end gap-1')">
                <RowActions :row="props" :item="item" :heading="heading" />
            </div>
            <FieldError v-if="error" :id="errorId(id)">{{ error }}</FieldError>
        </TableCell>
    </ListItem>
</template>
