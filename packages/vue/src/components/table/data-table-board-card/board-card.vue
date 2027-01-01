<script setup lang="ts">
import type { Column } from '@halogenhq/core';
import { cardImage, cardPlaces, factKind, hasSwatch, type RowState } from '@halogenhq/core/table';
import { computed } from 'vue';
import CardMenuTrigger from '@/components/table/data-table-board-menu/card-menu-trigger.vue';
import type { CardMenuController } from '@/components/table/data-table-board-menu/controller';
import BoardHandle from '@/components/table/data-table-board/board-handle.vue';
import { CardBox, CardCell, CardImage, DescriptionCell } from '@/components/table/data-table-cards';
import {
    ExpandCell,
    RowExpansionPanel,
    RowHooks,
    SelectRowCheckbox,
    useRows,
} from '@/components/table/data-table-cells';
import { cn } from '@/lib/cn';
import CardFact from './card-fact.vue';

// The corner at the end of the facts' line, whose room the line keeps. A mouse finds the checkbox there and drags the
// whole card, the keyboard finds the handle, and a finger has the handle until it selects cards.
const CHECKBOX =
    'absolute end-2.5 bottom-3 flex transition-opacity duration-100 pointer-coarse:hidden pointer-coarse:group-data-selecting/board:flex pointer-fine:opacity-0 pointer-fine:group-hover/card:opacity-100 pointer-fine:focus-within:opacity-100 pointer-fine:group-data-selecting/board:opacity-100';

const HANDLE =
    'absolute end-1.5 bottom-2 z-1 flex rounded-md bg-card-raised empty:hidden pointer-coarse:group-data-selecting/board:hidden pointer-fine:not-focus-within:pointer-events-none pointer-fine:not-focus-within:opacity-0';

// A card as narrow as a board's column: its title with the menu at the end of the first line, then one line for each of
// the description and the facts, 24 px apart.
const { state, columns, linkColumn, isFixed } = defineProps<{
    state: RowState;
    // Of what describes the card, which a screen reader reads after its name.
    factsId: string;
    label: string;
    columns: Column[];
    // Titles a card whose columns name no title.
    linkColumn: string | undefined;
    controller: CardMenuController;
    isMovable: boolean;
    // It keeps to its column.
    isFixed: boolean;
    instructions: string;
}>();
const rows = useRows();
const record = computed(() => state.record);
// Over the card's own surface.
const tint = computed(() => rows.tint(state.record, 0, 'pinned'));
const places = computed(() => cardPlaces(columns, linkColumn, rows.linkColumns, record.value));
// As on the cards of a phone, a swatch leads the line under the title.
const lead = computed(() =>
    places.value.under || places.value.description
        ? places.value.meta.find((column) => hasSwatch(column, record.value))
        : undefined,
);
const image = computed(() => cardImage(columns, linkColumn));
const facts = computed(() => {
    const { badge, meta } = places.value;
    const kinds = columns
        .filter((column) => (column.card === 'meta' || meta.includes(column)) && column !== lead.value)
        .map((column) => factKind(column, record.value));
    const isLabelled = (column: Column) => {
        const kind = factKind(column, record.value);
        return (
            kind === null ||
            typeof record.value[column.name] === 'boolean' ||
            kinds.filter((other) => other === kind).length > 1
        );
    };
    return [
        ...(badge ? [{ column: badge, labelled: false }] : []),
        ...meta.filter((column) => column !== lead.value).map((column) => ({ column, labelled: isLabelled(column) })),
    ];
});
const hasActions = computed(() => Object.keys(state.actions).length > 0);
</script>

<template>
    <CardBox
        :state="state"
        is-cell
        :class="
            cn(
                'flex-col flex-nowrap items-stretch gap-1 border-transparent bg-card-raised shadow-xs contrast-more:border-border',
                tint,
            )
        "
    >
        <div class="flex min-w-0 items-start gap-2">
            <CardImage v-if="image" :column="image" :value="record[image.name]" />
            <!-- Over the target of the control under it, and 24 px high where the title takes one line. -->
            <div
                v-if="places.title"
                :data-column="places.title.name"
                class="relative z-1 flex min-w-0 flex-1 font-semibold wrap-break-word [&_*]:max-w-full [&_*]:min-w-0 [&_a]:-my-0.5 [&_a]:py-0.5"
            >
                <CardCell :column="places.title" :record="record" without-description />
            </div>
            <div class="-my-0.5 ms-auto -me-1.5 flex shrink-0">
                <CardMenuTrigger
                    v-if="hasActions || state.canSelect || !isFixed"
                    :state="state"
                    :controller="controller"
                    :selects-only="!hasActions && isFixed"
                />
            </div>
        </div>
        <div :id="factsId" class="contents">
            <div
                v-if="places.under || places.description"
                class="flex min-w-0 items-center gap-2 text-[0.8125rem]/5 text-muted-foreground"
            >
                <!-- Its control's target reaches past the line, which stays as high as its text. -->
                <div
                    v-if="lead"
                    :data-column="lead.name"
                    class="-my-3 flex max-w-1/2 min-w-0 shrink-0 text-foreground has-[button]:-me-2"
                >
                    <span class="sr-only">{{ `${lead.label}: ` }}</span>
                    <CardCell :column="lead" :record="record" truncate />
                </div>
                <span v-if="places.under" :data-column="places.title!.name" data-cell-description="" class="truncate">{{
                    places.under
                }}</span>
                <DescriptionCell v-else-if="places.description" :column="places.description" :record="record" />
            </div>
            <div v-if="places.description && places.under" class="flex min-w-0 text-muted-foreground">
                <DescriptionCell :column="places.description" :record="record" />
            </div>
            <div class="mt-0.5 flex min-h-6 min-w-0 pointer-coarse:pe-6">
                <dl
                    v-if="facts.length > 0"
                    class="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-3 gap-y-1 text-[0.8125rem]/5 [&_a]:-my-1 [&_a]:min-h-6"
                >
                    <CardFact
                        v-for="{ column, labelled } in facts"
                        :key="column.name"
                        :column="column"
                        :record="record"
                        :labelled="labelled"
                    />
                </dl>
            </div>
        </div>
        <div v-if="state.expands || rows.hasHooks" class="flex items-center justify-end gap-1">
            <RowHooks />
            <ExpandCell inline />
        </div>
        <RowExpansionPanel />
        <div :class="CHECKBOX"><SelectRowCheckbox /></div>
        <div :class="cn(HANDLE, tint)">
            <BoardHandle v-if="isMovable" :value="state.key" :label="label" :instructions="instructions" />
        </div>
    </CardBox>
</template>
