import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import type { Paginator } from '@/types';

/** The page sizes of the selector, as `halogen::table::PER_PAGE_OPTIONS`. The server caps any size at 100. */
export const PER_PAGE_OPTIONS = [10, 25, 50, 100];

/** The JSON of Laravel for Rust's `CursorPaginator`, which a table with `cursor_paginate()` sends. */
export type CursorPaginator<T> = {
    data: T[];
    per_page: number;
    next_cursor: string | null;
    prev_cursor: string | null;
};

/** The query-string changes of a page visit. `undefined` drops a parameter. */
export type PaginationChanges = { page?: number; per_page?: number; cursor?: string };

type Props<T> = {
    records: Paginator<T> | CursorPaginator<T>;
    onChange: (changes: PaginationChanges) => void;
};

export function isCursorPaginator<T>(records: Paginator<T> | CursorPaginator<T>): records is CursorPaginator<T> {
    return 'next_cursor' in records;
}

export function DataTablePagination<T>({ records, onChange }: Props<T>) {
    const sizes = [...new Set([...PER_PAGE_OPTIONS, records.per_page])].sort((a, b) => a - b);
    const items = sizes.map((size) => ({ value: String(size), label: String(size) }));

    let summary: string;
    let previous: PaginationChanges | null;
    let next: PaginationChanges | null;
    let position: string | null = null;
    if (isCursorPaginator(records)) {
        summary = records.data.length ? `Showing ${records.data.length} results` : 'No results';
        previous = records.prev_cursor ? { cursor: records.prev_cursor } : null;
        next = records.next_cursor ? { cursor: records.next_cursor } : null;
    } else {
        summary = records.total ? `Showing ${records.from} to ${records.to} of ${records.total} results` : 'No results';
        previous = records.current_page > 1 ? { page: records.current_page - 1 } : null;
        next = records.current_page < records.last_page ? { page: records.current_page + 1 } : null;
        position = `Page ${records.current_page} of ${Math.max(records.last_page, 1)}`;
    }

    return (
        <div className="flex flex-wrap items-center justify-between gap-2 text-sm text-muted-foreground">
            <span>{summary}</span>
            <div className="flex flex-wrap items-center gap-2">
                <span>Rows per page</span>
                <Select
                    items={items}
                    value={String(records.per_page)}
                    onValueChange={(value) => onChange({ per_page: Number(value), page: undefined, cursor: undefined })}
                >
                    <SelectTrigger aria-label="Rows per page" size="sm" className="w-18">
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
                    Previous
                </Button>
                {position && <span>{position}</span>}
                <Button variant="outline" size="sm" disabled={!next} onClick={() => next && onChange(next)}>
                    Next
                    <ChevronRightIcon />
                </Button>
            </div>
        </div>
    );
}
