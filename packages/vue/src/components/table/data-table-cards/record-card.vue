<script setup lang="ts">
import type { Column, ColumnLayout } from '@halogenhq/core';
import {
    actsOnTitleLine,
    cardImage,
    cardPlaces,
    firstColumn,
    isControlColumn,
    type RowState,
} from '@halogenhq/core/table';
import { computed } from 'vue';
import {
    ActionsCell,
    ExpandCell,
    RowExpansionPanel,
    SelectRowCheckbox,
    useRows,
} from '@/components/table/data-table-cells';
import { ItemContent, ItemMedia } from '@/components/ui/item';
import { cn } from '@/lib/cn';
import CardBox from './card-box.vue';
import CardImage from './card-image.vue';
import CardPart from './card-part.vue';
import CardPlaces from './card-places.vue';

const LINE =
    'rounded-none border-x-0 border-t-0 px-4 py-3 last:border-b-0 data-[state=selected]:border-border data-[state=selected]:bg-muted focus-visible:ring-ring focus-visible:ring-inset';

// The main action beside the menu, in a box as high as the menu's button, however high its own is. In the narrowest list
// a label would leave the title no room for its words, so it ends the card on a line of its own.
const BESIDE_MENU =
    'flex h-7 items-center not-has-[:is(a,button)]:hidden has-[+:empty]:-me-1 @max-xs/list:-end-2.5 @max-xs/list:bottom-0 @max-xs/list:has-[:is(a,button):not([aria-label])]:absolute';
// Under a finger the action's target and that of a control on the last line reach past their lines, and keep apart.
const CONTENT =
    'relative block min-w-0 @max-xs/list:has-[[data-beside-menu]_:is(a,button):not([aria-label])]:pb-8 @max-xs/list:has-[[data-beside-menu]_:is(a,button):not([aria-label])]:pointer-coarse:pb-10';

const { state, columns, layout, linkColumn, selectable, isBrief } = defineProps<{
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
const places = computed(() => cardPlaces(columns, linkColumn, rows.linkColumns, state.record));
const hasActionBeside = computed(
    () =>
        rows.reserved.primary &&
        !laidOut.value &&
        !(isBrief && places.value.title && places.value.badge) &&
        actsOnTitleLine(places.value),
);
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
        <ItemMedia v-if="image" class="self-start"
            ><CardImage :column="image" :value="state.record[image.name]"
        /></ItemMedia>
        <!-- Blocks around a float rather than flex columns, which would keep the lines under the first one beside the
             actions too. A finger's targets reach past the buttons, so there a control on the second line stays beside them. -->
        <ItemContent :class="CONTENT">
            <div
                :class="
                    cn(
                        'float-end ms-2 -me-1.5 -mt-1 -mb-1.5 flex items-center has-[:is(a,button)]:min-h-7 gap-1 empty:hidden *:empty:hidden pointer-coarse:mb-1 pointer-coarse:gap-2.5',
                        startsWithControl && 'mt-0 pointer-coarse:mt-2',
                        actsOnTitleLine(places) && 'pointer-coarse:group-has-[dl_:is(a,button)]/card:mb-2',
                    )
                "
            >
                <ExpandCell inline />
                <div v-if="hasActionBeside" data-beside-menu="" :class="BESIDE_MENU">
                    <ActionsCell place="primary" />
                </div>
                <ActionsCell :place="laidOut ? 'inline' : 'menu'" />
            </div>
            <template v-if="laidOut">
                <div v-for="(part, index) in laidOut" :key="index" :class="cn(index > 0 && 'mt-1')">
                    <CardPart :part="part" :columns="byName" :record="state.record" />
                </div>
            </template>
            <CardPlaces v-else :places="places" :state="state" :is-brief="isBrief" />
            <RowExpansionPanel />
        </ItemContent>
    </CardBox>
</template>
