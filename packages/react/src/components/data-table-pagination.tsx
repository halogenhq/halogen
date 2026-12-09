import type {
    CursorPaginator,
    Paginator,
    PaginatorLink,
    Records,
    ResourceRecord,
    Table,
    Translator,
} from '@halogenhq/core';
import {
    cappedTotal,
    extremePages,
    leavesPagesOut,
    pageTurn,
    typedPage,
    type PageChange as PaginationChanges,
} from '@halogenhq/core/table';
import { ChevronLeftIcon, ChevronRightIcon, ChevronsLeftIcon, ChevronsRightIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useTranslator } from '@/lib/i18n';

type Props = {
    records: Records;
    /** The table's schema, whose page sizes, links and pages the footer follows. */
    table: Pick<
        Table,
        | 'paginationPageOptions'
        | 'allPaginationPageOption'
        | 'maxSelectableRecords'
        | 'withoutPagination'
        | 'extremePaginationLinks'
        | 'countLimit'
    >;
    /** Whether the search engine found more records than the list reads, whose total is then approximate. */
    searchCapped?: boolean;
    onChange: (changes: PaginationChanges) => void;
};

export function isCursorPaginator(records: Records): records is CursorPaginator<ResourceRecord> {
    return 'next_cursor' in records;
}

/**
 * The range of records that the page shows out of how many match, as the paginator knows them, which the table also
 * announces after a visit that changes its records. A `capped` total reads as that many and more.
 */
export function paginationSummary(records: Records, t: Translator, capped: number | null = null): string {
    if (isCursorPaginator(records)) {
        const count = records.data.length;
        return count ? t('table.pagination.results', { count }) : t('table.pagination.empty');
    }
    if (capped !== null)
        return t('table.pagination.capped_range', {
            from: records.from ?? 0,
            to: records.to ?? 0,
            count: capped,
        });
    if ('total' in records)
        return records.total
            ? t('table.pagination.range', {
                  from: records.from ?? 0,
                  to: records.to ?? 0,
                  count: records.total,
              })
            : t('table.pagination.empty');
    return records.from
        ? t('table.pagination.simple_range', {
              from: records.from,
              to: records.to ?? records.from,
          })
        : t('table.pagination.empty');
}

/**
 * The footer of a table: the range of records it shows, the page sizes it offers, with "All" for the table's
 * `allPaginationPageOption`, and the previous, next and numbered pages, with the first and the last for its
 * `extremePaginationLinks` and a field to type a page's number in when the numbered pages leave some out. A table
 * `withoutPagination` offers no page sizes, and previous and next only when more records match than its one page holds.
 * A total past the table's `countLimit`, or of a search that found more than the list reads, reads as that many and
 * more, with previous and next alone and no last page. A page turned carries the list's total, which the server then
 * doesn't count again.
 *
 * It lays itself out by its own width, on one row: the pager alone in a narrow one, which says the page it shows out of
 * how many, then the range, the page sizes, the numbered pages and the field as the row has room for them.
 *
 * It shows nothing under an empty result, which has no other page. A page turned through it brings the table's top into
 * view and moves the focus to the table's caption once the page's records arrive, so that a long page doesn't open at
 * its bottom.
 */
export function DataTablePagination({ records, table, searchCapped = false, onChange }: Props) {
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
    let numbered: Paginator<ResourceRecord> | null = null;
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
    const pager = !table.withoutPagination || previous || next;
    // A capped total knows no last page, whose number the links and the field would guess.
    const pages = capped === null ? numbered : null;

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
                                <SelectTrigger aria-label={t('table.pagination.per_page')} size="sm" className="w-18">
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
                        <nav aria-label={t('table.pagination.label')} className="flex items-center gap-1">
                            {table.extremePaginationLinks && (
                                <Button
                                    variant="outline"
                                    size="icon-sm"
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
                                disabled={!previous}
                                onClick={() => previous && turn(previous)}
                            >
                                <ChevronLeftIcon className="rtl:rotate-180" />
                                {t('table.pagination.previous')}
                            </Button>
                            {pages && (
                                <>
                                    <span className="px-1 @5xl:hidden">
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
                            <Button variant="outline" size="sm" disabled={!next} onClick={() => next && turn(next)}>
                                {t('table.pagination.next')}
                                <ChevronRightIcon className="rtl:rotate-180" />
                            </Button>
                            {table.extremePaginationLinks && 'last_page' in records && capped === null && (
                                <Button
                                    variant="outline"
                                    size="icon-sm"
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

/**
 * A button for each page that the paginator's `links` list, with an ellipsis for the pages it leaves out, once the
 * footer is `5xl` wide. The first and last links are the previous and next pages, which have their own buttons.
 */
function PageLinks({
    records,
    onChange,
}: {
    records: Paginator<ResourceRecord>;
    onChange: (changes: PaginationChanges) => void;
}) {
    const t = useTranslator();
    return (
        <ul className="hidden items-center gap-1 @5xl:flex">
            {records.links.slice(1, -1).map((link: PaginatorLink, index) => {
                const page = link.page;
                return (
                    <li key={page ?? `gap-${index}`}>
                        {page ? (
                            <Button
                                variant={link.active ? 'default' : 'ghost'}
                                size="sm"
                                className="min-w-8"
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

/**
 * A field to type the number of a page in, once the footer is `6xl` wide, which the pager offers when its numbered
 * pages leave some out: Enter goes to that page, when the list has it.
 */
function PageJump({
    records,
    onChange,
}: {
    records: Paginator<ResourceRecord>;
    onChange: (changes: PaginationChanges) => void;
}) {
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
            className="hidden h-(--control-h-sm) w-28 @6xl:block"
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
