<script setup lang="ts">
import type { EntryAction, EntryStates, Infolist } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { mainColumn, pageCards } from '@halogenhq/core/page-cards';
import { computed } from 'vue';
import { GridLayout } from '@/components/fields/grid';
import type { InfolistContext } from '@/components/infolist/context';
import InfolistItems from '@/components/infolist/infolist-items.vue';
import { SectionBody, SectionCard } from '@/components/patterns/section';

// A lazy section asks for its entries' states as the prop `lazyEntries.<key>` once it scrolls into view.
const {
    infolist,
    record,
    entryUrls,
    lazyEntries = {},
    fillsPage = false,
} = defineProps<{
    infolist: Infolist;
    // With the states of the entries outside lazy sections.
    record: Readonly<Record<string, unknown>>;
    // By the entry's name.
    entryUrls: Record<string, string>;
    // The states of each lazy section that has loaded, by the section's key.
    lazyEntries?: Record<string, EntryStates>;
    // A page's infolist shows its entries in cards: its sections are cards, and the entries between them sit in a card
    // of their own.
    fillsPage?: boolean;
}>();
const slots = defineSlots<{
    // Only a record's View page runs an entry's suffix action.
    suffixAction?: (scope: EntryAction) => unknown;
    // Only a record's View page runs a section's record actions.
    headerAction?: (scope: EntryAction) => unknown;
    // What the record's page shows after the infolist, at the end of its main column when it has a side column.
    after?: () => unknown;
}>();

const columns = computed(() => gridColumns(infolist.columns));
const context = computed((): InfolistContext => ({
    values: record,
    urls: entryUrls,
    lazyEntries,
    columns: columns.value,
    suffixAction: slots.suffixAction,
    headerAction: slots.headerAction,
}));
const nested = computed((): InfolistContext => ({ ...context.value, nested: true }));
// The page's cards (core's `pageCards`): each run of entries between the sections sits in a card of its own.
const cards = computed(() => pageCards(infolist.components, 'view'));
const inColumn = computed(() => cards.value.every((card) => card.framed) && !!mainColumn(infolist.components, 'view'));
const framed = (): InfolistContext =>
    inColumn.value && slots.after ? { ...context.value, after: slots.after } : context.value;
</script>

<template>
    <GridLayout :columns="columns">
        <template v-if="fillsPage">
            <template v-for="(card, index) in cards" :key="index">
                <InfolistItems
                    v-if="card.framed"
                    :components="card.components"
                    :columns="columns"
                    fallback="full"
                    :context="framed()"
                />
                <div v-else class="col-span-full min-w-0">
                    <SectionCard>
                        <SectionBody>
                            <GridLayout :columns="columns">
                                <InfolistItems
                                    :components="card.components"
                                    :columns="columns"
                                    fallback="full"
                                    :context="nested"
                                />
                            </GridLayout>
                        </SectionBody>
                    </SectionCard>
                </div>
            </template>
            <div v-if="!inColumn && $slots.after" class="col-span-full flex min-w-0 flex-col gap-3 sm:gap-5">
                <slot name="after" />
            </div>
        </template>
        <InfolistItems v-else :components="infolist.components" :columns="columns" fallback="full" :context="context" />
    </GridLayout>
</template>
