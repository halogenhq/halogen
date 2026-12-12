import { ChevronRightIcon } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { TableCell, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';

type GroupProps = {
    /** What the group's row says, as core's `groupTitle` writes it. */
    title: string;
    /** Whether the group's records collapse under its row, which then toggles them. */
    collapsible: boolean;
    collapsed: boolean;
    onToggle: () => void;
};

/** The group's title, as a button that collapses and expands its records when the group is collapsible. */
function GroupTitle({ title, collapsible, collapsed, onToggle }: GroupProps) {
    if (!collapsible) return <span className="font-medium">{title}</span>;
    return (
        <Button type="button" variant="ghost" size="sm" className="-ms-2" aria-expanded={!collapsed} onClick={onToggle}>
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

/** The row over a group's records in a grouped table, across every column. */
export function DataTableGroupRow({ columns, ...group }: GroupProps & { columns: number }) {
    return (
        <TableRow data-group-row="" className="bg-inset hover:bg-inset">
            <TableCell colSpan={columns} className="py-1">
                <GroupTitle {...group} />
            </TableCell>
        </TableRow>
    );
}

/** The heading over a group's cards in a grouped list of cards. */
export function DataTableGroupHeading(group: GroupProps) {
    return (
        <h3 data-group-row="" className="flex min-h-(--control-h) items-center rounded-md bg-inset px-3 text-sm">
            <GroupTitle {...group} />
        </h3>
    );
}
