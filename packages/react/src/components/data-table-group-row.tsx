import type { SortLevel, TableGroup } from '@halogenhq/core';
import { levelParam } from '@halogenhq/core/table';
import { cn } from 'cn';
import { ChevronRightIcon } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { TableCell, TableRow } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';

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

type SelectProps = {
    groups: TableGroup[];
    /** The group that the list's records are grouped by, if any, and its direction. */
    value: SortLevel | null;
    onChange: (group: SortLevel | null) => void;
};

/** What groups a list's records: no group, or each of the table's groups, ascending or descending. */
export function DataTableGroupSelect({ groups, value, onChange }: SelectProps) {
    const t = useTranslator();
    const levels = groups.flatMap((group) => {
        const ascending = { name: group.name, descending: false };
        const descending = { name: group.name, descending: true };
        return [
            { level: ascending, label: t('table.sort.ascending', { label: group.label }) },
            { level: descending, label: t('table.sort.descending', { label: group.label }) },
        ];
    });
    const items = [
        { value: '', label: t('table.group.none') },
        ...levels.map(({ level, label }) => ({ value: levelParam(level), label })),
    ];
    return (
        <Select
            items={items}
            value={value ? levelParam(value) : ''}
            onValueChange={(next) => onChange(levels.find(({ level }) => levelParam(level) === next)?.level ?? null)}
        >
            <SelectTrigger aria-label={t('table.group.label')} className="w-full sm:w-auto">
                <SelectValue placeholder={t('table.group.label')} />
            </SelectTrigger>
            <SelectContent>
                {items.map((item) => (
                    <SelectItem key={item.value} value={item.value}>
                        {item.label}
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    );
}
