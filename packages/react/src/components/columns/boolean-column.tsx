import { CircleCheckIcon, CircleXIcon } from 'lucide-react';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { color, textColor } from '@/components/columns/color';
import { Placeholder } from '@/components/columns/placeholder';
import { cn } from '@/lib/utils';

/** A check in `trueColor` for `true` and a cross in `falseColor` for `false`. */
export function BooleanColumnCell({ column, value }: ColumnCellProps) {
    if (typeof value !== 'boolean') return <Placeholder />;
    const Icon = value ? CircleCheckIcon : CircleXIcon;
    const tone = value ? color(column.trueColor, 'success') : color(column.falseColor, 'danger');

    return <Icon className={cn('size-5', textColor(tone))} role="img" aria-label={value ? 'Yes' : 'No'} />;
}
