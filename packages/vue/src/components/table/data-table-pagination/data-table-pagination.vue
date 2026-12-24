<script setup lang="ts">
import type { Paginator, Records, Resource } from '@halogenhq/core';
import {
    cappedTotal,
    extremePages,
    fitsEveryPageSize,
    isCursorPaginator,
    leavesPagesOut,
    pageTurn,
    paginationSummary,
    type PageChange,
} from '@halogenhq/core/table';
import { ChevronLeftIcon, ChevronRightIcon, ChevronsLeftIcon, ChevronsRightIcon } from '@lucide/vue';
import { computed, useTemplateRef, watch } from 'vue';
import { Button } from '@/components/patterns/button';
import { useIsOnCard } from '@/components/table/list-frame';
import { CardFooter } from '@/components/ui/card';
import { Pagination, PaginationContent, PaginationItem } from '@/components/ui/pagination';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Bare } from '@/lib/bare';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import PageJump from './page-jump.vue';
import PageLinks from './page-links.vue';

// A page turned brings the table's top into view and the focus to its caption, so that a long page doesn't open at its
// bottom. The pages are the registry's pagination with buttons in place of its links: a turn visits the list in place,
// and its state isn't all in the address.
const {
    records,
    resource,
    searchCapped = false,
} = defineProps<{
    records: Records;
    resource: Pick<Resource, 'modelLabel' | 'pluralModelLabel' | 'table'>;
    // The search engine found more records than the list reads, so its total is approximate.
    searchCapped?: boolean;
    // The landmark's name, unique on the page, as a table that another page embeds needs.
    label: string;
}>();
const emit = defineEmits<{ change: [changes: PageChange] }>();
const t = useTranslator();
const isOnCard = useIsOnCard();
const table = computed(() => resource.table);
const items = computed(() =>
    table.value.paginationPageOptions.map((size) => ({
        value: String(size),
        label:
            table.value.allPaginationPageOption && size === table.value.maxSelectableRecords
                ? t('table.pagination.all')
                : String(size),
    })),
);
const root = useTemplateRef('root');
let turning = false;
function turn(changes: PageChange | null) {
    if (!changes) return;
    turning = true;
    emit('change', changes);
}
watch(
    () => records,
    () => {
        if (!turning) return;
        turning = false;
        const list = root.value?.closest<HTMLElement>('[data-halogen-table]');
        list?.scrollIntoView({ block: 'start' });
        list?.querySelector<HTMLElement>('caption')?.focus({ preventScroll: true });
    },
    { flush: 'post' },
);

type Turns = { previous: PageChange | null; next: PageChange | null; numbered: Paginator | null };
const turns = computed((): Turns => {
    if (isCursorPaginator(records))
        return {
            previous: records.prev_cursor ? { cursor: records.prev_cursor } : null,
            next: records.next_cursor ? { cursor: records.next_cursor } : null,
            numbered: null,
        };
    const page = records.current_page;
    if ('total' in records)
        return {
            previous: page > 1 ? pageTurn(records, page - 1) : null,
            next: page < records.last_page ? pageTurn(records, page + 1) : null,
            numbered: records,
        };
    return {
        previous: page > 1 ? { page: page - 1 } : null,
        next: records.next_page_url ? { page: page + 1 } : null,
        numbered: null,
    };
});
const capped = computed(() => cappedTotal(records, table.value.countLimit, searchCapped));
const extremes = computed(() =>
    table.value.extremePaginationLinks ? extremePages(records, capped.value !== null) : { first: null, last: null },
);
const fitsOnePage = computed(() => fitsEveryPageSize(records, table.value.paginationPageOptions, capped.value));
// One page has nowhere to turn.
const hasPager = computed(() => !!(turns.value.previous || turns.value.next));
// A capped total knows no last page, whose number the links and the field would guess.
const pages = computed(() => (capped.value === null ? turns.value.numbered : null));
// Four buttons leave a phone no room for the words of two.
const turnLabel = computed(() => cn(table.value.extremePaginationLinks && '@max-md:sr-only'));
const resize = (value: string | null) =>
    value && emit('change', { per_page: Number(value), page: undefined, cursor: undefined });
</script>

<template>
    <component
        :is="isOnCard ? CardFooter : Bare"
        v-if="records.data.length > 0 || turns.previous"
        v-bind="isOnCard ? { class: 'px-4 py-2.5' } : {}"
    >
        <div ref="root" class="@container min-w-0 flex-1">
            <div class="flex min-w-0 items-center gap-2 text-sm whitespace-nowrap">
                <!-- A narrow list has room for the pager or for the count. -->
                <span :class="cn('min-w-0 truncate text-muted-foreground', hasPager && 'hidden @xl:block')">{{
                    paginationSummary(records, resource, t, capped)
                }}</span>
                <div class="ms-auto flex items-center gap-2">
                    <div
                        v-if="!table.withoutPagination && items.length > 1 && !fitsOnePage"
                        class="hidden items-center gap-2 @lg:flex"
                    >
                        <span class="hidden text-muted-foreground @3xl:inline">{{
                            t('table.pagination.per_page')
                        }}</span>
                        <Select :items="items" :value="String(records.per_page)" @update:value="resize">
                            <SelectTrigger :aria-label="t('table.pagination.per_page')" class="w-18">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectGroup>
                                    <SelectItem v-for="item in items" :key="item.value" :value="item.value">{{
                                        item.label
                                    }}</SelectItem>
                                </SelectGroup>
                            </SelectContent>
                        </Select>
                    </div>
                    <Pagination v-if="hasPager" :aria-label="label" class="mx-0 w-auto">
                        <PaginationContent class="gap-1">
                            <PaginationItem v-if="table.extremePaginationLinks">
                                <Button
                                    variant="outline"
                                    size="icon"
                                    :aria-label="t('table.pagination.first')"
                                    :disabled="!extremes.first"
                                    @click="turn(extremes.first)"
                                >
                                    <ChevronsLeftIcon class="rtl:rotate-180" />
                                </Button>
                            </PaginationItem>
                            <PaginationItem>
                                <Button variant="ghost" :disabled="!turns.previous" @click="turn(turns.previous)">
                                    <ChevronLeftIcon data-icon="inline-start" class="rtl:rotate-180" />
                                    <span :class="turnLabel">{{ t('table.pagination.previous') }}</span>
                                </Button>
                            </PaginationItem>
                            <template v-if="pages">
                                <PaginationItem class="px-1 text-muted-foreground @5xl:hidden @max-xs:px-0">{{
                                    t('table.pagination.page', {
                                        page: pages.current_page,
                                        pages: Math.max(pages.last_page, 1),
                                    })
                                }}</PaginationItem>
                                <PageLinks :records="pages" @turn="turn" />
                            </template>
                            <PaginationItem v-else-if="turns.numbered" class="px-1 text-muted-foreground">{{
                                t('table.pagination.current_page', { page: turns.numbered.current_page })
                            }}</PaginationItem>
                            <PaginationItem>
                                <Button variant="ghost" :disabled="!turns.next" @click="turn(turns.next)">
                                    <span :class="turnLabel">{{ t('table.pagination.next') }}</span>
                                    <ChevronRightIcon data-icon="inline-end" class="rtl:rotate-180" />
                                </Button>
                            </PaginationItem>
                            <PaginationItem
                                v-if="table.extremePaginationLinks && 'last_page' in records && capped === null"
                            >
                                <Button
                                    variant="outline"
                                    size="icon"
                                    :aria-label="t('table.pagination.last')"
                                    :disabled="!extremes.last"
                                    @click="turn(extremes.last)"
                                >
                                    <ChevronsRightIcon class="rtl:rotate-180" />
                                </Button>
                            </PaginationItem>
                            <PaginationItem v-if="pages && leavesPagesOut(pages.links)" class="hidden @6xl:block">
                                <PageJump :records="pages" @turn="turn" />
                            </PaginationItem>
                        </PaginationContent>
                    </Pagination>
                </div>
            </div>
        </div>
    </component>
</template>
