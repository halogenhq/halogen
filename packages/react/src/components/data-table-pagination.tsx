import type { CursorPaginator, Paginator, PaginatorLink, Records, ResourceRecord, Translator } from '@halogenhq/core';
import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useTranslator } from '@/lib/i18n';

/** The query-string changes of a page visit. `undefined` drops a parameter. */
type PaginationChanges = { page?: number; per_page?: number; cursor?: string };

type Props = {
    records: Records;
    /** The page sizes that the table offers, `paginationPageOptions` in its schema. */
    options: number[];
    onChange: (changes: PaginationChanges) => void;
};

export function isCursorPaginator(records: Records): records is CursorPaginator<ResourceRecord> {
    return 'next_cursor' in records;
}

/** The number of records across every page, which only a numbered paginator with a total knows. */
export function recordsTotal(records: Records): number | null {
    return 'total' in records ? records.total : null;
}

/**
 * The range of records that the page shows out of how many match, as the paginator knows them, which the table also
 * announces after a visit that changes its records.
 */
export function paginationSummary(records: Records, t: Translator): string {
    if (isCursorPaginator(records)) {
        const count = records.data.length;
        return count ? t('table.pagination.results', { count }) : t('table.pagination.empty');
    }
    if ('total' in records)
        return records.total
            ? t('table.pagination.range', { from: records.from ?? 0, to: records.to ?? 0, count: records.total })
            : t('table.pagination.empty');
    return records.from
        ? t('table.pagination.simple_range', { from: records.from, to: records.to ?? records.from })
        : t('table.pagination.empty');
}

/**
 * The footer of a table: the range of records it shows, the page sizes it offers, and the previous, next and numbered
 * pages. It shows nothing under an empty result, which has no other page. A page turned through it brings the table's
 * top into view and moves the focus to the table's caption once the page's records arrive, so that a long page doesn't
 * open at its bottom.
 */
export function DataTablePagination({ records, options, onChange }: Props) {
    const t = useTranslator();
    const items = options.map((size) => ({ value: String(size), label: String(size) }));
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
        previous = records.current_page > 1 ? { page: records.current_page - 1 } : null;
        next = records.current_page < records.last_page ? { page: records.current_page + 1 } : null;
    } else {
        previous = records.current_page > 1 ? { page: records.current_page - 1 } : null;
        next = records.next_page_url ? { page: records.current_page + 1 } : null;
    }
    if (records.data.length === 0 && !previous) return null;

    return (
        <div ref={root} className="flex flex-wrap items-center justify-between gap-2 text-sm text-muted-foreground">
            <span>{paginationSummary(records, t)}</span>
            <div className="flex flex-wrap items-center gap-2">
                {items.length > 1 && (
                    <>
                        <span>{t('table.pagination.per_page')}</span>
                        <Select
                            items={items}
                            value={String(records.per_page)}
                            onValueChange={(value) =>
                                value && onChange({ per_page: Number(value), page: undefined, cursor: undefined })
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
                    </>
                )}
                <nav aria-label={t('table.pagination.label')} className="flex items-center gap-1">
                    <Button variant="outline" size="sm" disabled={!previous} onClick={() => previous && turn(previous)}>
                        <ChevronLeftIcon />
                        {t('table.pagination.previous')}
                    </Button>
                    {numbered && (
                        <>
                            <span className="px-1 sm:hidden">
                                {t('table.pagination.page', {
                                    page: numbered.current_page,
                                    pages: Math.max(numbered.last_page, 1),
                                })}
                            </span>
                            <PageLinks links={numbered.links} onChange={turn} />
                        </>
                    )}
                    <Button variant="outline" size="sm" disabled={!next} onClick={() => next && turn(next)}>
                        {t('table.pagination.next')}
                        <ChevronRightIcon />
                    </Button>
                </nav>
            </div>
        </div>
    );
}

/**
 * A button for each page that the paginator's `links` list, with an ellipsis for the pages it leaves out, from `sm`
 * up. The first and last links are the previous and next pages, which have their own buttons.
 */
function PageLinks({ links, onChange }: { links: PaginatorLink[]; onChange: (changes: PaginationChanges) => void }) {
    const t = useTranslator();
    return (
        <ul className="hidden items-center gap-1 sm:flex">
            {links.slice(1, -1).map((link, index) => {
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
                                onClick={() => !link.active && onChange({ page })}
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
