import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useTranslator } from '@/lib/i18n';
import type { CursorPaginator, Paginator } from '@/types';

/** The page sizes of the selector, as `halogen::table::PER_PAGE_OPTIONS`. The server caps any size at 100. */
const PER_PAGE_OPTIONS = [10, 25, 50, 100];

/** The query-string changes of a page visit. `undefined` drops a parameter. */
type PaginationChanges = { page?: number; per_page?: number; cursor?: string };

type Props<T> = {
    records: Paginator<T> | CursorPaginator<T>;
    onChange: (changes: PaginationChanges) => void;
};

export function isCursorPaginator<T>(records: Paginator<T> | CursorPaginator<T>): records is CursorPaginator<T> {
    return 'next_cursor' in records;
}

export function DataTablePagination<T>({ records, onChange }: Props<T>) {
    const t = useTranslator();
    const sizes = [...new Set([...PER_PAGE_OPTIONS, records.per_page])].sort((a, b) => a - b);
    const items = sizes.map((size) => ({ value: String(size), label: String(size) }));

    let summary: string;
    let previous: PaginationChanges | null;
    let next: PaginationChanges | null;
    let position: string | null = null;
    if (isCursorPaginator(records)) {
        const count = records.data.length;
        summary = count ? t('table.pagination.results', { count }) : t('table.pagination.empty');
        previous = records.prev_cursor ? { cursor: records.prev_cursor } : null;
        next = records.next_cursor ? { cursor: records.next_cursor } : null;
    } else {
        summary = records.total
            ? t('table.pagination.range', { from: records.from ?? 0, to: records.to ?? 0, count: records.total })
            : t('table.pagination.empty');
        previous = records.current_page > 1 ? { page: records.current_page - 1 } : null;
        next = records.current_page < records.last_page ? { page: records.current_page + 1 } : null;
        position = t('table.pagination.page', { page: records.current_page, pages: Math.max(records.last_page, 1) });
    }

    return (
        <div className="flex flex-wrap items-center justify-between gap-2 text-sm text-muted-foreground">
            <span>{summary}</span>
            <div className="flex flex-wrap items-center gap-2">
                <span>{t('table.pagination.per_page')}</span>
                <Select
                    items={items}
                    value={String(records.per_page)}
                    onValueChange={(value) => onChange({ per_page: Number(value), page: undefined, cursor: undefined })}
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
                <Button variant="outline" size="sm" disabled={!previous} onClick={() => previous && onChange(previous)}>
                    <ChevronLeftIcon />
                    {t('table.pagination.previous')}
                </Button>
                {position && <span>{position}</span>}
                <Button variant="outline" size="sm" disabled={!next} onClick={() => next && onChange(next)}>
                    {t('table.pagination.next')}
                    <ChevronRightIcon />
                </Button>
            </div>
        </div>
    );
}
