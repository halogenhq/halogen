<script setup lang="ts">
import type { Column } from '@halogenhq/core';
import { WITHOUT_TEXT, cardPlaces, cellDescription, hasSwatch, isDateColumn, showsMark } from '@halogenhq/core/table';
import { computed } from 'vue';
import { ActionsCell, useRows, type RowState } from '@/components/table/data-table-cells';
import { cn } from '@/lib/cn';
import CardCell from './card-cell.vue';
import DescriptionCell from './description-cell.vue';

// Its margins are the gaps, whose last one the list's own margin takes back.
const FACT = 'me-3 my-0.5 inline-flex max-w-[calc(100%-var(--spacing)*3)] min-w-0 gap-1';

// The first fact stays beside the action, however wide it is: cut before an icon, and on a line of its own before a label,
// whose width no rule knows.
const BESIDE_ACTION = [
    'peer-has-[[aria-label]]/action:[&>:first-child]:max-w-[calc(100%-var(--spacing)*11.5)]',
    'pointer-coarse:peer-has-[[aria-label]]/action:[&>:first-child]:max-w-[calc(100%-var(--spacing)*14.5)]',
    'peer-has-[:is(a,button):not([aria-label]),[role=group]]/action:[&>:first-child]:flex',
];

const { columns, linkColumn, state, isBrief } = defineProps<{
    columns: Column[];
    linkColumn: string | undefined;
    state: RowState;
    isBrief?: boolean;
}>();
const rows = useRows();
const record = computed(() => state.record);
const places = computed(() => cardPlaces(columns, linkColumn, rows.linkColumns, record.value));
const under = computed(() => places.value.title && cellDescription(places.value.title, record.value));
// A swatch is a mark for the eye to run down a list, so its column leads the line under the title. Without such a line it
// stays with the facts.
const lead = computed(() =>
    under.value || places.value.description
        ? places.value.meta.find((column) => hasSwatch(column, record.value))
        : undefined,
);
const facts = computed(() => places.value.meta.filter((column) => column !== lead.value));
</script>

<template>
    <div v-if="isBrief && places.title && places.badge" class="flex min-w-0 items-center gap-3">
        <div :data-column="places.title.name" class="min-w-0 flex-1 truncate font-medium">
            <CardCell :column="places.title" :record="record" without-description truncate />
        </div>
        <div :data-column="places.badge.name" class="flex shrink-0">
            <span class="sr-only">{{ `${places.badge.label}: ` }}</span>
            <CardCell :column="places.badge" :record="record" />
        </div>
    </div>
    <template v-else>
        <!-- A word longer than the card breaks at its edge: the cell's inline boxes keep to the title's width rather than
             to their longest word. They are inline here, so that only the first line makes room for the actions, but for a
             list, for images and colors, and for an icon's or an avatar's row. -->
        <div
            v-if="places.title"
            :data-column="places.title.name"
            class="text-base/5.5 font-semibold wrap-break-word [&_*]:max-w-full [&_*]:min-w-0 [&_span:has(>svg)]:flex [&_span:not(:has(>svg),[data-cell-list],[data-cell-values],:has(>[data-slot=avatar]),[data-slot=avatar],[data-slot=avatar]_*)]:inline"
        >
            <CardCell :column="places.title" :record="record" without-description />
        </div>
        <!-- The room around it keeps a lead's target clear of the title's and the facts' own. -->
        <div
            v-if="under || places.description"
            :class="
                cn(
                    'mt-1 clear-end flex min-w-0 items-center gap-2 text-sm text-muted-foreground',
                    lead && 'pointer-coarse:py-1.5',
                )
            "
        >
            <!-- Its control's target reaches past the line, which stays as high as its text, and its padding is the gap
                 after it. -->
            <div
                v-if="lead"
                :data-column="lead.name"
                class="-my-3 flex max-w-1/2 min-w-0 shrink-0 text-foreground has-[button]:-me-2"
            >
                <span class="sr-only">{{ `${lead.label}: ` }}</span>
                <CardCell :column="lead" :record="record" truncate />
            </div>
            <span v-if="under" :data-column="places.title!.name" data-cell-description="" class="truncate">{{
                under
            }}</span>
            <DescriptionCell v-else-if="places.description" :column="places.description" :record="record" />
        </div>
        <div v-if="places.description && under" class="mt-1 flex min-w-0 text-muted-foreground">
            <DescriptionCell :column="places.description" :record="record" />
        </div>
        <!-- The facts flow as text around the action's float, so that only their first line makes room for it. Right under
             the title, its target starts where the menu's ends. -->
        <div
            :class="
                cn(
                    'flow-root min-w-0 text-sm empty:hidden',
                    (places.title || places.description) && 'mt-1 pt-1',
                    rows.reserved.primary &&
                        (under || places.description ? 'pointer-coarse:pt-2' : 'clear-end pointer-coarse:pt-5'),
                )
            "
        >
            <!-- As high as the line whose middle it stands on, however high its button is. -->
            <div
                v-if="rows.reserved.primary"
                class="peer/action float-end -me-2.5 flex h-lh items-center empty:hidden pointer-coarse:mb-3"
            >
                <ActionsCell place="primary" />
            </div>
            <!-- The gap keeps the tooltip of one line 24 px clear of a control on the next, and a link is 24 px high, as the
                 row's controls can be right under it, on a line that stays as high as its text. -->
            <dl
                v-if="places.badge || facts.length > 0"
                :class="cn('-my-0.5 -me-3 [&_a]:-my-1 [&_a]:min-h-6', BESIDE_ACTION)"
            >
                <!-- First, so that the badges of a list's cards line up. -->
                <div v-if="places.badge" :class="FACT">
                    <dt class="sr-only">{{ places.badge.label }}</dt>
                    <dd :data-column="places.badge.name" class="flex min-w-0">
                        <CardCell :column="places.badge" :record="record" />
                    </dd>
                </div>
                <div
                    v-for="column in facts"
                    :key="column.name"
                    :class="cn(FACT, WITHOUT_TEXT.has(column.component) ? 'items-center' : 'items-baseline')"
                >
                    <!-- An avatar or a swatch marks what the value is, as the label would. -->
                    <dt :class="cn('shrink-0 text-muted-foreground', showsMark(column, record) && 'sr-only')">
                        {{ column.label }}
                    </dt>
                    <!-- The value cuts its own text, so a tooltip's trigger in it keeps its hit area. -->
                    <dd :data-column="column.name" class="flex min-w-0">
                        <CardCell :column="column" :record="record" :truncate="!isDateColumn(column)" />
                    </dd>
                </div>
            </dl>
        </div>
    </template>
</template>
