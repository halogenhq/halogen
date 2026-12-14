import { ChevronRightIcon } from 'lucide-react';
import { disclosureToggle } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { TableCell, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';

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

export function DataTableGroupRow({ columns, ...group }: GroupProps & { columns: number }) {
    return (
        <TableRow data-group-row="" className="bg-inset hover:bg-inset">
            <TableCell colSpan={columns} className="py-1">
                <GroupTitle {...group} />
            </TableCell>
        </TableRow>
    );
}

export function DataTableGroupHeading(group: GroupProps) {
    return (
        <h3 data-group-row="" className="flex min-h-control items-center rounded-md bg-inset px-3 text-sm">
            <GroupTitle {...group} />
        </h3>
    );
}
