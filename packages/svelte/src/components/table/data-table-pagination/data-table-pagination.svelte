<script lang="ts">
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
    import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import ChevronsLeftIcon from '@lucide/svelte/icons/chevrons-left';
    import ChevronsRightIcon from '@lucide/svelte/icons/chevrons-right';
    import { Button } from '@/components/patterns/button';
    import { useIsOnCard } from '@/components/table/list-frame';
    import { CardFooter } from '@/components/ui/card';
    import { Pagination, PaginationContent, PaginationItem } from '@/components/ui/pagination';
    import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import PageJump from './page-jump.svelte';
    import PageLinks from './page-links.svelte';

    // A page turned brings the table's top into view and the focus to its caption, so that a long page doesn't open at its
    // bottom. The pages are the registry's pagination with buttons in place of its links: a turn visits the list in place,
    // and its state isn't all in the address.
    let {
        records,
        resource,
        searchCapped = false,
        label,
        onChange,
    }: {
        records: Records;
        resource: Pick<Resource, 'modelLabel' | 'pluralModelLabel' | 'table'>;
        // The search engine found more records than the list reads, so its total is approximate.
        searchCapped?: boolean;
        // The landmark's name, unique on the page, as a table that another page embeds needs.
        label: string;
        onChange: (changes: PageChange) => void;
    } = $props();

    const t = useTranslator();
    const isOnCard = useIsOnCard();
    const table = $derived(resource.table);
    const items = $derived(
        table.paginationPageOptions.map((size) => ({
            value: String(size),
            label:
                table.allPaginationPageOption && size === table.maxSelectableRecords
                    ? t('table.pagination.all')
                    : String(size),
        })),
    );
    let root = $state<HTMLElement | null>(null);
    let turning = false;
    function turn(changes: PageChange | null) {
        if (!changes) return;
        turning = true;
        onChange(changes);
    }
    $effect(() => {
        void records;
        if (!turning) return;
        turning = false;
        const list = root?.closest<HTMLElement>('[data-halogen-table]');
        list?.scrollIntoView({ block: 'start' });
        list?.querySelector<HTMLElement>('caption')?.focus({ preventScroll: true });
    });

    type Turns = { previous: PageChange | null; next: PageChange | null; numbered: Paginator | null };
    const turns = $derived.by((): Turns => {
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
    const capped = $derived(cappedTotal(records, table.countLimit, searchCapped));
    const extremes = $derived(
        table.extremePaginationLinks ? extremePages(records, capped !== null) : { first: null, last: null },
    );
    const fitsOnePage = $derived(fitsEveryPageSize(records, table.paginationPageOptions, capped));
    // One page has nowhere to turn.
    const hasPager = $derived(!!(turns.previous || turns.next));
    // A capped total knows no last page, whose number the links and the field would guess.
    const pages = $derived(capped === null ? turns.numbered : null);
    // Four buttons leave a phone no room for the words of two.
    const turnLabel = $derived(cn(table.extremePaginationLinks && '@max-md:sr-only'));
    const resize = (value: string | null) =>
        value && onChange({ per_page: Number(value), page: undefined, cursor: undefined });
</script>

{#if records.data.length > 0 || turns.previous}
    {#snippet body()}
        <div class="@container min-w-0 flex-1" bind:this={root}>
            <div class="flex min-w-0 items-center gap-2 text-sm whitespace-nowrap">
                <!-- A narrow list has room for the pager or for the count. -->
                <span class={cn('min-w-0 truncate text-muted-foreground', hasPager && 'hidden @xl:block')}>
                    {paginationSummary(records, resource, t, capped)}
                </span>
                <div class="ms-auto flex items-center gap-2">
                    {#if !table.withoutPagination && items.length > 1 && !fitsOnePage}
                        <div class="hidden items-center gap-2 @lg:flex">
                            <span class="hidden text-muted-foreground @3xl:inline">
                                {t('table.pagination.per_page')}
                            </span>
                            <Select {items} bind:value={() => String(records.per_page), resize}>
                                <SelectTrigger class="w-18" aria-label={t('table.pagination.per_page')}>
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    <SelectGroup>
                                        {#each items as item (item.value)}
                                            <SelectItem value={item.value}>{item.label}</SelectItem>
                                        {/each}
                                    </SelectGroup>
                                </SelectContent>
                            </Select>
                        </div>
                    {/if}
                    {#if hasPager}
                        <Pagination class="mx-0 w-auto" aria-label={label}>
                            <PaginationContent class="gap-1">
                                {#if table.extremePaginationLinks}
                                    <PaginationItem>
                                        <Button
                                            variant="outline"
                                            size="icon"
                                            aria-label={t('table.pagination.first')}
                                            disabled={!extremes.first}
                                            onclick={() => turn(extremes.first)}
                                        >
                                            <ChevronsLeftIcon class="rtl:rotate-180" />
                                        </Button>
                                    </PaginationItem>
                                {/if}
                                <PaginationItem>
                                    <Button
                                        variant="ghost"
                                        disabled={!turns.previous}
                                        onclick={() => turn(turns.previous)}
                                    >
                                        <ChevronLeftIcon class="rtl:rotate-180" data-icon="inline-start" />
                                        <span class={turnLabel}>{t('table.pagination.previous')}</span>
                                    </Button>
                                </PaginationItem>
                                {#if pages}
                                    <PaginationItem class="px-1 text-muted-foreground @5xl:hidden @max-xs:px-0">
                                        {t('table.pagination.page', {
                                            page: pages.current_page,
                                            pages: Math.max(pages.last_page, 1),
                                        })}
                                    </PaginationItem>
                                    <PageLinks records={pages} onTurn={turn} />
                                {:else if turns.numbered}
                                    <PaginationItem class="px-1 text-muted-foreground">
                                        {t('table.pagination.current_page', { page: turns.numbered.current_page })}
                                    </PaginationItem>
                                {/if}
                                <PaginationItem>
                                    <Button variant="ghost" disabled={!turns.next} onclick={() => turn(turns.next)}>
                                        <span class={turnLabel}>{t('table.pagination.next')}</span>
                                        <ChevronRightIcon class="rtl:rotate-180" data-icon="inline-end" />
                                    </Button>
                                </PaginationItem>
                                {#if table.extremePaginationLinks && 'last_page' in records && capped === null}
                                    <PaginationItem>
                                        <Button
                                            variant="outline"
                                            size="icon"
                                            aria-label={t('table.pagination.last')}
                                            disabled={!extremes.last}
                                            onclick={() => turn(extremes.last)}
                                        >
                                            <ChevronsRightIcon class="rtl:rotate-180" />
                                        </Button>
                                    </PaginationItem>
                                {/if}
                                {#if pages && leavesPagesOut(pages.links)}
                                    <PaginationItem class="hidden @6xl:block">
                                        <PageJump records={pages} onTurn={turn} />
                                    </PaginationItem>
                                {/if}
                            </PaginationContent>
                        </Pagination>
                    {/if}
                </div>
            </div>
        </div>
    {/snippet}
    {#if isOnCard}
        <CardFooter class="px-4 py-2.5">{@render body()}</CardFooter>
    {:else}
        {@render body()}
    {/if}
{/if}
