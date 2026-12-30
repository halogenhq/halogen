<script setup lang="ts">
import type { RowState } from '@halogenhq/core/table';
import { provide, type HTMLAttributes } from 'vue';
import { ROW, useRows } from '@/components/table/data-table-cells';
import { Item } from '@/components/ui/item';
import { cn } from '@/lib/cn';
import { useSnapshot } from '@/lib/use-snapshot';

// A record's box, which takes the clicks of the card and draws alone as the selection changes. The click only widens the
// target of the card's own link and checkbox, which take the keys.
const {
    state,
    isCell = false,
    class: className,
} = defineProps<{
    state: RowState;
    // The one cell of a board's row, which carries the record's key, rather than an item of the cards' list.
    isCell?: boolean;
    class?: HTMLAttributes['class'];
}>();
const rows = useRows();
provide(ROW, () => state);
const isSelected = useSnapshot(rows.selection, ({ keys }) => keys.has(state.key));
const click = (event: MouseEvent) => rows.click(event, state);
</script>

<template>
    <Item
        variant="outline"
        :class="
            cn(
                '@container group/card relative min-w-0 content-start bg-card data-[state=selected]:border-primary has-[[data-loading]]:bg-muted/50 has-[[data-row-link]]:cursor-pointer [&_[data-cell-values]]:min-w-0 [&_[data-cell-values]]:flex-wrap [&_[data-cell-values]_img]:max-w-full',
                rows.tint(state.record, 0),
                state.clicks && 'cursor-pointer',
                className,
            )
        "
    >
        <template #render="{ props, children }">
            <component
                :is="isCell ? 'div' : 'li'"
                v-bind="props"
                :role="isCell ? 'gridcell' : undefined"
                :data-record-row="isCell ? undefined : state.key"
                :data-state="isSelected ? 'selected' : undefined"
                @mousedown="click"
                @mouseup="click"
                @click="click"
                ><component :is="children"
            /></component>
        </template>
        <slot />
    </Item>
</template>
