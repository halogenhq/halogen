import { cn } from 'cn';
import { CircleCheckIcon, CircleXIcon } from 'lucide-react';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { forValue, textColor } from '@/components/columns/color';
import { isBlank, Placeholder } from '@/components/columns/placeholder';
import { Icon } from '@/components/icon';
import type { IconColumn } from '@/types';

/**
 * A `boolean` column shows `true` as `trueIcon` (a check) in `trueColor` (success) and `false` as `falseIcon`
 * (a cross) in `falseColor` (danger). Any other shows the icon that `icons[value]` names, in `colors[value]`.
 */
export function IconColumnCell({ column, value }: ColumnCellProps<IconColumn>) {
    if (column.boolean) {
        if (typeof value !== 'boolean') return <Placeholder />;
        const tone = value ? (column.trueColor ?? 'success') : (column.falseColor ?? 'danger');
        const name = value ? column.trueIcon : column.falseIcon;
        const className = cn('size-5', textColor(tone));
        const label = value ? 'Yes' : 'No';
        if (name) return <Icon name={name} className={className} role="img" aria-label={label} />;
        const Default = value ? CircleCheckIcon : CircleXIcon;
        return <Default className={className} role="img" aria-label={label} />;
    }

    const name = forValue(column.icons, value)?.icon;
    if (isBlank(value) || !name) return <Placeholder />;
    const tone = forValue(column.colors, value)?.color;
    return (
        <Icon
            name={name}
            className={cn('size-5', tone && textColor(tone))}
            role="img"
            aria-label={typeof value === 'object' ? JSON.stringify(value) : String(value)}
        />
    );
}
