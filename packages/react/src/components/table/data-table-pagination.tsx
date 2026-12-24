import type { Paginator, PaginatorLink, Records, Resource } from '@halogenhq/core';
import {
    cappedTotal,
    extremePages,
    fitsEveryPageSize,
    isCursorPaginator,
    leavesPagesOut,
    pageTurn,
    paginationSummary,
    typedPage,
    type PageChange as PaginationChanges,
} from '@halogenhq/core/table';
import { ChevronLeftIcon, ChevronRightIcon, ChevronsLeftIcon, ChevronsRightIcon } from 'lucide-react';
import { use, useEffect, useRef, useState } from 'react';
import { Button } from '@/components/patterns/button';
import { Input } from '@/components/ui/input';
import { CardFooter } from '@/components/ui/card';
import { Pagination, PaginationContent, PaginationEllipsis, PaginationItem } from '@/components/ui/pagination';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { ListCardContext } from '@/components/table/list-frame';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    records: Records;
    resource: Pick<Resource, 'modelLabel' | 'pluralModelLabel' | 'table'>;
    // The search engine found more records than the list reads, so its total is approximate.
    searchCapped?: boolean;
    // The landmark's name, unique on the page, as a table that another page embeds needs.
    label: string;
    onChange: (changes: PaginationChanges) => void;
};

// A page turned brings the table's top into view and the focus to its caption, so that a long page doesn't open at its
// bottom. The pages are the registry's pagination with buttons in place of its links: a turn visits the list in place, and
// its state isn't all in the address.
export function DataTablePagination({ records, resource, searchCapped = false, label, onChange }: Props) {
    const { table } = resource;
    const t = useTranslator();
    const items = table.paginationPageOptions.map((size) => ({
        value: String(size),
        label:
            table.allPaginationPageOption && size === table.maxSelectableRecords
                ? t('table.pagination.all')
                : String(size),
    }));
    const isOnCard = use(ListCardContext);
    const root = useRef<HTMLDivElement>(null);
    const turning = useRef(false);
    const turn = (changes: PaginationChanges) => {
        turning.current = true;
        onChange(changes);
    };

    useEffect(() => {
        if (!turning.current) return;
        turning.current = false;
        const table = root.current?.closest<HTMLElement>('[data-halogen-table]');
        table?.scrollIntoView({ block: 'start' });
        table?.querySelector<HTMLElement>('caption')?.focus({ preventScroll: true });
    }, [records]);

    let previous: PaginationChanges | null;
    let next: PaginationChanges | null;
    let numbered: Paginator | null = null;
    if (isCursorPaginator(records)) {
        previous = records.prev_cursor ? { cursor: records.prev_cursor } : null;
        next = records.next_cursor ? { cursor: records.next_cursor } : null;
    } else if ('total' in records) {
        numbered = records;
        previous = records.current_page > 1 ? pageTurn(records, records.current_page - 1) : null;
        next = records.current_page < records.last_page ? pageTurn(records, records.current_page + 1) : null;
    } else {
        previous = records.current_page > 1 ? { page: records.current_page - 1 } : null;
        next = records.next_page_url ? { page: records.current_page + 1 } : null;
    }
    if (records.data.length === 0 && !previous) return null;
    const capped = cappedTotal(records, table.countLimit, searchCapped);
    const extremes = table.extremePaginationLinks
        ? extremePages(records, capped !== null)
        : { first: null, last: null };
    const fitsOnePage = fitsEveryPageSize(records, table.paginationPageOptions, capped);
    // One page has nowhere to turn.
    const pager = previous || next;
    // A capped total knows no last page, whose number the links and the field would guess.
    const pages = capped === null ? numbered : null;
    // Four buttons leave a phone no room for the words of two.
    const turnLabel = cn(table.extremePaginationLinks && '@max-md:sr-only');

    const footer = (
        <div ref={root} className="@container min-w-0 flex-1">
            <div className="flex min-w-0 items-center gap-2 text-sm whitespace-nowrap">
                {/* A narrow list has room for the pager or for the count. */}
                <span className={cn('min-w-0 truncate text-muted-foreground', pager && 'hidden @xl:block')}>
                    {paginationSummary(records, resource, t, capped)}
                </span>
                <div className="ms-auto flex items-center gap-2">
                    {!table.withoutPagination && items.length > 1 && !fitsOnePage && (
                        <div className="hidden items-center gap-2 @lg:flex">
                            <span className="hidden text-muted-foreground @3xl:inline">
                                {t('table.pagination.per_page')}
                            </span>
                            <Select
                                items={items}
                                value={String(records.per_page)}
                                onValueChange={(value) =>
                                    value &&
                                    onChange({
                                        per_page: Number(value),
                                        page: undefined,
                                        cursor: undefined,
                                    })
                                }
                            >
                                <SelectTrigger aria-label={t('table.pagination.per_page')} className="w-18">
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    <SelectGroup>
                                        {items.map((item) => (
                                            <SelectItem key={item.value} value={item.value}>
                                                {item.label}
                                            </SelectItem>
                                        ))}
                                    </SelectGroup>
                                </SelectContent>
                            </Select>
                        </div>
                    )}
                    {pager && (
                        <Pagination aria-label={label} className="mx-0 w-auto">
                            <PaginationContent className="gap-1">
                                {table.extremePaginationLinks && (
                                    <PaginationItem>
                                        <Button
                                            variant="outline"
                                            size="icon"
                                            aria-label={t('table.pagination.first')}
                                            disabled={!extremes.first}
                                            onClick={() => extremes.first && turn(extremes.first)}
                                        >
                                            <ChevronsLeftIcon className="rtl:rotate-180" />
                                        </Button>
                                    </PaginationItem>
                                )}
                                <PaginationItem>
                                    <Button
                                        variant="ghost"
                                        disabled={!previous}
                                        onClick={() => previous && turn(previous)}
                                    >
                                        <ChevronLeftIcon data-icon="inline-start" className="rtl:rotate-180" />
                                        <span className={turnLabel}>{t('table.pagination.previous')}</span>
                                    </Button>
                                </PaginationItem>
                                {pages && (
                                    <PaginationItem className="px-1 text-muted-foreground @5xl:hidden @max-xs:px-0">
                                        {t('table.pagination.page', {
                                            page: pages.current_page,
                                            pages: Math.max(pages.last_page, 1),
                                        })}
                                    </PaginationItem>
                                )}
                                {pages && <PageLinks records={pages} onChange={turn} />}
                                {numbered && !pages && (
                                    <PaginationItem className="px-1 text-muted-foreground">
                                        {t('table.pagination.current_page', { page: numbered.current_page })}
                                    </PaginationItem>
                                )}
                                <PaginationItem>
                                    <Button variant="ghost" disabled={!next} onClick={() => next && turn(next)}>
                                        <span className={turnLabel}>{t('table.pagination.next')}</span>
                                        <ChevronRightIcon data-icon="inline-end" className="rtl:rotate-180" />
                                    </Button>
                                </PaginationItem>
                                {table.extremePaginationLinks && 'last_page' in records && capped === null && (
                                    <PaginationItem>
                                        <Button
                                            variant="outline"
                                            size="icon"
                                            aria-label={t('table.pagination.last')}
                                            disabled={!extremes.last}
                                            onClick={() => extremes.last && turn(extremes.last)}
                                        >
                                            <ChevronsRightIcon className="rtl:rotate-180" />
                                        </Button>
                                    </PaginationItem>
                                )}
                                {pages && leavesPagesOut(pages.links) && (
                                    <PaginationItem className="hidden @6xl:block">
                                        <PageJump records={pages} onChange={turn} />
                                    </PaginationItem>
                                )}
                            </PaginationContent>
                        </Pagination>
                    )}
                </div>
            </div>
        </div>
    );
    return isOnCard ? <CardFooter className="px-4 py-2.5">{footer}</CardFooter> : footer;
}

// The first and last links are the previous and next pages, which have their own buttons.
function PageLinks({ records, onChange }: { records: Paginator; onChange: (changes: PaginationChanges) => void }) {
    const t = useTranslator();
    return records.links.slice(1, -1).map((link: PaginatorLink, index) => {
        const page = link.page;
        return (
            <PaginationItem key={page ?? `gap-${index}`} className="hidden @5xl:block">
                {page ? (
                    <Button
                        variant={link.active ? 'outline' : 'ghost'}
                        className={cn('min-w-8', !link.active && 'text-muted-foreground')}
                        aria-label={t('table.pagination.go_to_page', { page })}
                        aria-current={link.active ? 'page' : undefined}
                        onClick={() => !link.active && onChange(pageTurn(records, page))}
                    >
                        {page}
                    </Button>
                ) : (
                    <PaginationEllipsis />
                )}
            </PaginationItem>
        );
    });
}

function PageJump({ records, onChange }: { records: Paginator; onChange: (changes: PaginationChanges) => void }) {
    const t = useTranslator();
    const [text, setText] = useState('');
    const lastPage = records.last_page;
    return (
        <Input
            type="number"
            inputMode="numeric"
            min={1}
            max={lastPage}
            value={text}
            placeholder={t('table.pagination.jump')}
            aria-label={t('table.pagination.jump')}
            className="w-28"
            onValueChange={setText}
            onKeyDown={(event) => {
                if (event.key !== 'Enter') return;
                const page = typedPage(text, lastPage);
                if (page === null) return;
                setText('');
                onChange(pageTurn(records, page));
            }}
        />
    );
}
