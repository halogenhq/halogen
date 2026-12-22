import type { Paginator, PaginatorLink, Records, Table } from '@halogenhq/core';
import {
    cappedTotal,
    extremePages,
    isCursorPaginator,
    leavesPagesOut,
    pageTurn,
    paginationSummary,
    typedPage,
    type PageChange as PaginationChanges,
} from '@halogenhq/core/table';
import { ChevronLeftIcon, ChevronRightIcon, ChevronsLeftIcon, ChevronsRightIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { controlSurface, fieldSurface } from '@/components/fields/control-state';

type Props = {
    records: Records;
    table: Pick<
        Table,
        | 'paginationPageOptions'
        | 'allPaginationPageOption'
        | 'maxSelectableRecords'
        | 'withoutPagination'
        | 'extremePaginationLinks'
        | 'countLimit'
    >;
    // The search engine found more records than the list reads, so its total is approximate.
    searchCapped?: boolean;
    // The landmark's name, unique on the page, as a table that another page embeds needs.
    label: string;
    onChange: (changes: PaginationChanges) => void;
};

// The pager is a band of its own at the density's small control height. Its buttons keep its muted text, as its page
// links do, so that the current page alone reads in the foreground. A page turned brings the table's top into view and
// the focus to its caption, so that a long page doesn't open at its bottom.
export function DataTablePagination({ records, table, searchCapped = false, label, onChange }: Props) {
    const t = useTranslator();
    const items = table.paginationPageOptions.map((size) => ({
        value: String(size),
        label:
            table.allPaginationPageOption && size === table.maxSelectableRecords
                ? t('table.pagination.all')
                : String(size),
    }));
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
    // One page has nowhere to turn.
    const pager = previous || next;
    // A capped total knows no last page, whose number the links and the field would guess.
    const pages = capped === null ? numbered : null;
    // Four buttons leave a phone no room for the words of two.
    const turnLabel = cn(table.extremePaginationLinks && '@max-md:sr-only');

    return (
        <div ref={root} className="@container">
            <div className="flex min-w-0 items-center gap-2 text-sm whitespace-nowrap text-muted-foreground">
                <span className="hidden min-w-0 truncate @xl:block">{paginationSummary(records, t, capped)}</span>
                <div className="ms-auto flex items-center gap-2">
                    {!table.withoutPagination && items.length > 1 && (
                        <div className="hidden items-center gap-2 @lg:flex">
                            <span className="hidden @3xl:inline">{t('table.pagination.per_page')}</span>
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
                                <SelectTrigger
                                    aria-label={t('table.pagination.per_page')}
                                    size="sm"
                                    className={cn('w-18 data-[size=sm]:h-control-sm', fieldSurface)}
                                >
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    {items.map((item) => (
                                        <SelectItem key={item.value} value={item.value}>
                                            {item.label}
                                        </SelectItem>
                                    ))}
                                </SelectContent>
                            </Select>
                        </div>
                    )}
                    {pager && (
                        <nav aria-label={label} className="flex items-center gap-1">
                            {table.extremePaginationLinks && (
                                <Button
                                    variant="outline"
                                    size="icon-sm"
                                    className={cn('size-control-sm', controlSurface, 'text-muted-foreground')}
                                    aria-label={t('table.pagination.first')}
                                    disabled={!extremes.first}
                                    onClick={() => extremes.first && turn(extremes.first)}
                                >
                                    <ChevronsLeftIcon className="rtl:rotate-180" />
                                </Button>
                            )}
                            <Button
                                variant="outline"
                                size="sm"
                                className={cn('h-control-sm', controlSurface, 'text-muted-foreground')}
                                disabled={!previous}
                                onClick={() => previous && turn(previous)}
                            >
                                <ChevronLeftIcon className="rtl:rotate-180" />
                                <span className={turnLabel}>{t('table.pagination.previous')}</span>
                            </Button>
                            {pages && (
                                <>
                                    <span className="px-1 @5xl:hidden @max-xs:px-0">
                                        {t('table.pagination.page', {
                                            page: pages.current_page,
                                            pages: Math.max(pages.last_page, 1),
                                        })}
                                    </span>
                                    <PageLinks records={pages} onChange={turn} />
                                </>
                            )}
                            {numbered && !pages && (
                                <span className="px-1">
                                    {t('table.pagination.current_page', {
                                        page: numbered.current_page,
                                    })}
                                </span>
                            )}
                            <Button
                                variant="outline"
                                size="sm"
                                className={cn('h-control-sm', controlSurface, 'text-muted-foreground')}
                                disabled={!next}
                                onClick={() => next && turn(next)}
                            >
                                <span className={turnLabel}>{t('table.pagination.next')}</span>
                                <ChevronRightIcon className="rtl:rotate-180" />
                            </Button>
                            {table.extremePaginationLinks && 'last_page' in records && capped === null && (
                                <Button
                                    variant="outline"
                                    size="icon-sm"
                                    className={cn('size-control-sm', controlSurface, 'text-muted-foreground')}
                                    aria-label={t('table.pagination.last')}
                                    disabled={!extremes.last}
                                    onClick={() => extremes.last && turn(extremes.last)}
                                >
                                    <ChevronsRightIcon className="rtl:rotate-180" />
                                </Button>
                            )}
                            {pages && leavesPagesOut(pages.links) && <PageJump records={pages} onChange={turn} />}
                        </nav>
                    )}
                </div>
            </div>
        </div>
    );
}

// The first and last links are the previous and next pages, which have their own buttons. The current page is marked by
// a muted fill, weight and text colour together, never by a fill alone. The fill is the table's hover step, since the
// accent barely shows on the page's background.
function PageLinks({ records, onChange }: { records: Paginator; onChange: (changes: PaginationChanges) => void }) {
    const t = useTranslator();
    return (
        <ul className="hidden items-center gap-1 @5xl:flex">
            {records.links.slice(1, -1).map((link: PaginatorLink, index) => {
                const page = link.page;
                return (
                    <li key={page ?? `gap-${index}`}>
                        {page ? (
                            <Button
                                variant="ghost"
                                size="sm"
                                className={cn(
                                    'h-control-sm min-w-control-sm',
                                    link.active &&
                                        'bg-(--row-hover) font-semibold text-foreground hover:bg-(--row-hover) dark:hover:bg-(--row-hover)',
                                )}
                                aria-label={t('table.pagination.go_to_page', { page })}
                                aria-current={link.active ? 'page' : undefined}
                                onClick={() => !link.active && onChange(pageTurn(records, page))}
                            >
                                {page}
                            </Button>
                        ) : (
                            <span aria-hidden="true" className="px-1">
                                …
                            </span>
                        )}
                    </li>
                );
            })}
        </ul>
    );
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
            className={cn('hidden h-control-sm w-28 @6xl:block', fieldSurface)}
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
