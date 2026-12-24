import { ChevronRightIcon } from 'lucide-react';
import { Button } from '@/components/patterns/button';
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
        <Button type="button" variant="ghost" size="sm" className="-ms-2" aria-expanded={!collapsed} onClick={onToggle}>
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
            <TableCell colSpan={columns} className="py-1">
                {/* As wide as the table's box at most, where a table that scrolls is wider. */}
                <div className="sticky start-2 flex w-fit max-w-[calc(100cqw-(--spacing(4)))] flex-wrap items-center gap-x-3 gap-y-0.5 whitespace-normal">
                    <GroupTitle {...group} />
                    {summary}
                </div>
            </TableCell>
        </TableRow>
    );
}

export function DataTableGroupHeading({ summary, level: Heading, ...group }: HeadingProps & { level: HeadingLevel }) {
    return (
        <div
            data-group-row=""
            className="flex min-h-8 flex-wrap items-center gap-x-3 gap-y-0.5 rounded-md bg-muted px-3 py-1 text-sm"
        >
            <Heading className="min-w-0">
                <GroupTitle {...group} />
            </Heading>
            {summary}
        </div>
    );
}
