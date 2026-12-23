import { ChevronRightIcon } from 'lucide-react';
import { disclosureToggle } from '@/components/fields/control-state';
import { Button } from '@/components/patterns/button';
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
            className={cn('-ms-2', disclosureToggle)}
            aria-expanded={!collapsed}
            onClick={onToggle}
        >
            <ChevronRightIcon
                aria-hidden="true"
                className={cn(
                    'transition-transform duration-(--duration-fast) motion-reduce:transition-none',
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
        <TableRow data-group-row="" className="bg-inset hover:bg-inset">
            <TableCell colSpan={columns} className="px-(--cell-padding) py-1">
                {/* As wide as the table's box at most, where a table that scrolls is wider. */}
                <div className="sticky start-(--cell-padding) flex w-fit max-w-[calc(100cqw-2*var(--cell-padding))] flex-wrap items-center gap-x-3 gap-y-0.5 whitespace-normal">
                    <GroupTitle {...group} />
                    {summary}
                </div>
            </TableCell>
        </TableRow>
    );
}

export function DataTableGroupHeading({ summary, ...group }: HeadingProps) {
    return (
        <div
            data-group-row=""
            className="flex min-h-control flex-wrap items-center gap-x-3 gap-y-0.5 rounded-md bg-inset px-3 py-1 text-sm"
        >
            <h3 className="min-w-0">
                <GroupTitle {...group} />
            </h3>
            {summary}
        </div>
    );
}
