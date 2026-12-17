import { colorClass } from '@halogenhq/core';
import { ArrowDownUpIcon, CheckIcon } from 'lucide-react';
import { DisabledTrigger } from '@/components/actions/action-trigger';
import { controlSurface } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import { TableHead } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The rows that move, which only a list that the user reorders loads.
export const reorderChunk = () => import('@/components/table/data-table-reorder');

type ToggleProps = {
    reordering: boolean;
    onToggle: (reordering: boolean) => void;
    inTableOrder: boolean;
};

// The server writes every record's position, so the rows move only while the list shows them all in the table's order.
// The rows' code starts loading as the pointer or the focus reaches the button.
export function ReorderToggle({ reordering, onToggle, inTableOrder }: ToggleProps) {
    const t = useTranslator();
    const label = t(reordering ? 'table.reorder.disable' : 'table.reorder.enable');
    const icon = reordering ? <CheckIcon aria-hidden="true" /> : <ArrowDownUpIcon aria-hidden="true" />;
    if (!reordering && !inTableOrder) {
        return (
            <DisabledTrigger
                button={{ size: 'md' }}
                content={
                    <>
                        {icon}
                        {label}
                    </>
                }
                reason={t('table.reorder.unavailable')}
            />
        );
    }
    const load = () => void reorderChunk();
    return (
        <Button
            variant={reordering ? 'default' : 'outline'}
            className={cn('h-control', reordering ? colorClass('primary', 'solid') : controlSurface)}
            onPointerEnter={load}
            onFocus={load}
            onClick={() => onToggle(!reordering)}
        >
            {icon}
            {label}
        </Button>
    );
}

export function ReorderHead({ rowSpan }: { rowSpan?: number }) {
    const t = useTranslator();
    return (
        <TableHead rowSpan={rowSpan} className="w-10">
            <span className="sr-only">{t('forms.fields.sortable.column')}</span>
        </TableHead>
    );
}
