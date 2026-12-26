<script setup lang="ts">
import type { Column, ColumnLayout } from '@halogenhq/core';
import { cardImage, firstColumn, isControlColumn } from '@halogenhq/core/table';
import { computed } from 'vue';
import {
    ActionsCell,
    ExpandCell,
    RowExpansionPanel,
    SelectRowCheckbox,
    useRows,
    type RowState,
} from '@/components/table/data-table-cells';
import { ItemContent, ItemMedia } from '@/components/ui/item';
import { cn } from '@/lib/cn';
import CardBox from './card-box.vue';
import CardImage from './card-image.vue';
import CardPart from './card-part.vue';
import CardPlaces from './card-places.vue';

const LINE =
    'rounded-none border-x-0 border-t-0 px-4 py-3 last:border-b-0 data-[state=selected]:border-border data-[state=selected]:bg-muted focus-visible:ring-inset';

const { state, columns, layout, linkColumn, selectable } = defineProps<{
    state: RowState;
    columns: Column[];
    layout: ColumnLayout[] | undefined;
    linkColumn: string | undefined;
    selectable: boolean;
    isLine: boolean;
    isBrief?: boolean;
}>();
const rows = useRows();
const byName = computed(() => new Map(columns.map((column) => [column.name, column])));
const laidOut = computed(() => (layout?.length ? layout : undefined));
const image = computed(() => (laidOut.value ? undefined : cardImage(columns, linkColumn)));
// On the middle of a control that starts the card, which is higher than a line of text.
const startsWithControl = computed(() => {
    const first = laidOut.value ? undefined : firstColumn(columns, linkColumn, rows.linkColumns, state.record);
    return !!first && isControlColumn(first) && !!rows.edit(state, first.name);
});
</script>

<template>
    <CardBox :state="state" :class="cn(isLine && LINE)">
        <!-- As a row keeps its checkbox's cell, so that the card's image and lines start where the others' do. -->
        <ItemMedia
            v-if="state.canSelect || selectable"
            :class="cn('self-start pt-0.5', startsWithControl && 'pt-1.5 pointer-coarse:pt-3.5')"
        >
            <SelectRowCheckbox v-if="state.canSelect" />
            <span v-else aria-hidden="true" class="size-4 shrink-0" />
        </ItemMedia>
        <ItemMedia v-if="image"><CardImage :column="image" :value="state.record[image.name]" /></ItemMedia>
        <!-- Blocks around a float rather than flex columns, which would keep the lines under the first one beside the
             actions too. A finger's targets reach past the buttons, so there the second line stays beside them. -->
        <ItemContent class="block min-w-0">
            <div
                :class="
                    cn(
                        'float-end ms-2 -me-1.5 -mt-1 -mb-1.5 flex items-center gap-1 empty:hidden pointer-coarse:mb-1 pointer-coarse:gap-2.5',
                        startsWithControl && 'mt-0 pointer-coarse:mt-2',
                    )
                "
            >
                <ExpandCell v-if="rows.expands" inline />
                <ActionsCell :place="laidOut ? 'inline' : 'menu'" />
            </div>
            <template v-if="laidOut">
                <div v-for="(part, index) in laidOut" :key="index" :class="cn(index > 0 && 'mt-1')">
                    <CardPart :part="part" :columns="byName" :record="state.record" />
                </div>
            </template>
            <CardPlaces v-else :columns="columns" :link-column="linkColumn" :state="state" :is-brief="isBrief" />
            <RowExpansionPanel />
        </ItemContent>
    </CardBox>
</template>
