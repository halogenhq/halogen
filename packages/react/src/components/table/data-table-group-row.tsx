import { ChevronRightIcon } from 'lucide-react';
import { Button } from '@/components/patterns/button';
import { CELL } from '@/components/table/data-table-cells';
import type { HeadingLevel } from '@/components/table/list-frame';
import { TableCell, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import type { ReactNode } from 'react';

type GroupProps = {
    title: string;
    collapsible: boolean;
    collapsed: boolean;
    onToggle: () => void;
};

function GroupTitle({ title, collapsible, collapsed, onToggle }: GroupProps) {
    if (!collapsible) return <span className="font-medium">{title}</span>;
    return (
        <Button
            type="button"
            variant="ghost"
            size="sm"
            className="-ms-2.75"
            aria-expanded={!collapsed}
            onClick={onToggle}
        >
            <ChevronRightIcon
                aria-hidden="true"
                className={cn(
                    'transition-transform duration-100 motion-reduce:transition-none',
                    collapsed ? 'rtl:rotate-180' : 'rotate-90',
                )}
            />
            <span className="font-medium">{title}</span>
        </Button>
    );
}

type HeadingProps = GroupProps & {
    // At the heading's end, for a group that is collapsed or sums up a single column.
    summary?: ReactNode;
};

export function DataTableGroupRow({ columns, summary, ...group }: HeadingProps & { columns: number }) {
    return (
        <TableRow data-group-row="" className="bg-muted hover:bg-muted">
            <TableCell colSpan={columns} className={cn(CELL, 'py-1')}>
                {/* As wide as the table's box at most, where a table that scrolls is wider. */}
                <div className="sticky start-(--select-padding,var(--cell-padding)) flex w-fit max-w-[calc(100cqw-(--spacing(8)))] flex-wrap items-center gap-x-3 gap-y-0.5 whitespace-normal">
                    <GroupTitle {...group} />
                    {summary}
                </div>
            </TableCell>
        </TableRow>
    );
}

type GroupHeadingProps = HeadingProps & {
    level: HeadingLevel;
    // From edge to edge of the list's card, between ruled records.
    isBand?: boolean;
};

export function DataTableGroupHeading({ summary, level: Heading, isBand, ...group }: GroupHeadingProps) {
    return (
        <div
            data-group-row=""
            className={cn(
                'flex flex-wrap items-center gap-x-3 gap-y-0.5 bg-muted py-1 text-sm',
                isBand ? 'min-h-10 border-b px-4' : 'min-h-8 rounded-md px-3',
            )}
        >
            <Heading className="min-w-0">
                <GroupTitle {...group} />
            </Heading>
            {summary}
        </div>
    );
}
