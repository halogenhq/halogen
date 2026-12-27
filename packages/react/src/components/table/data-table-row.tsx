import { rows, type RowsOptions } from '@halogenhq/core/rows';
import { createParts, type PartProps } from '@ui-sdk/react/primitive';
import { TableBody, TableRow } from '@/components/ui/table';
import { useNavigation } from '@/hooks/use-row-navigation';
import { cn } from '@/lib/cn';

const parts = createParts(rows, { root: 'tbody', row: 'tr' });

// Core's `rows` moves the keyboard along the rows. The shortcut sheet lists its keys while the table shows.
export function RecordRows(props: RowsOptions & PartProps<'tbody'>) {
    useNavigation('rows');
    useNavigation('branches', !!props.onBranchToggle);
    return <parts.Root render={<TableBody />} {...props} />;
}

// `index` is the row's among those that the table shows. Core's `record-row` pattern draws the focus ring on the cells,
// above the pinned ones.
export function RecordRow({ value, index, className, ...props }: { value: string; index: number } & PartProps<'tr'>) {
    return (
        <parts.Row
            render={<TableRow />}
            {...props}
            value={value}
            index={index}
            className={cn('record-row transition-none', typeof className === 'string' ? className : undefined)}
        />
    );
}
