import { rows, type RowsOptions } from '@halogenhq/core/rows';
import { createParts, type PartProps } from '@ui-sdk/react/primitive';
import { TableBody, TableRow } from '@/components/ui/table';
import { useRowNavigation } from '@/hooks/use-row-navigation';
import { cn } from '@/lib/cn';

const parts = createParts(rows, { root: 'tbody', row: 'tr' });

/**
 * The body of a table whose rows the keyboard moves along, on core's `rows`: one tab stop, ↑ and ↓ along the rows,
 * Home and End to the first and the last, Enter to follow a row's link, and Space or `x` to select it through
 * `onRowToggle`. The shortcut sheet lists the keys while it shows.
 */
export function RecordRows(props: RowsOptions & PartProps<'tbody'>) {
    useRowNavigation();
    return <parts.Root render={<TableBody />} {...props} />;
}

/**
 * A record's row in `RecordRows`, keyed by the record's `value`, at `index` among the rows the table shows, whose
 * focus ring core's `record-row` pattern draws on its cells, above the pinned ones (UX-008).
 */
export function RecordRow({ value, index, className, ...props }: { value: string; index: number } & PartProps<'tr'>) {
    return (
        <parts.Row
            render={<TableRow />}
            {...props}
            value={value}
            index={index}
            className={cn('record-row', typeof className === 'string' ? className : undefined)}
        />
    );
}
