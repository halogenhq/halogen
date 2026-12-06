import type { IconColumn } from '@halogenhq/core';
import { cn } from 'cn';
import { CircleCheckIcon, CircleXIcon } from 'lucide-react';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { forValue, textColor } from '@/components/columns/color';
import { isBlank, Placeholder } from '@/components/columns/placeholder';
import { Icon } from '@/components/icon';
import { useTranslator } from '@/lib/i18n';

/**
 * A `boolean` column shows `true` as `trueIcon` (a check) in `trueColor` (success) and `false` as `falseIcon`
 * (a cross) in `falseColor` (danger). Any other shows the icon that `icons[value]` names, in `colors[value]`.
 */
export function IconColumnCell({ column, value }: ColumnCellProps<IconColumn>) {
    return <IconValue format={column} value={value} />;
}

/** How an icon column or an icon entry shows its value. */
export type IconFormat = Pick<
    IconColumn,
    'boolean' | 'trueIcon' | 'falseIcon' | 'trueColor' | 'falseColor' | 'icons' | 'colors'
>;

/** The value's icon, or `placeholder` (a dash by default) when it has none. */
export function IconValue({
    format,
    value,
    placeholder,
}: {
    format: IconFormat;
    value: unknown;
    placeholder?: string | null;
}) {
    const t = useTranslator();
    if (format.boolean) {
        if (typeof value !== 'boolean') return <Placeholder text={placeholder} />;
        const tone = value ? (format.trueColor ?? 'success') : (format.falseColor ?? 'danger');
        const name = value ? format.trueIcon : format.falseIcon;
        const className = cn('size-5', textColor(tone));
        const label = t(value ? 'values.true' : 'values.false');
        if (name) return <Icon name={name} className={className} role="img" aria-label={label} />;
        const Default = value ? CircleCheckIcon : CircleXIcon;
        return <Default className={className} role="img" aria-label={label} />;
    }

    const name = forValue(format.icons, value)?.icon;
    if (isBlank(value) || !name) return <Placeholder text={placeholder} />;
    const tone = forValue(format.colors, value)?.color;
    return (
        <Icon
            name={name}
            className={cn('size-5', tone && textColor(tone))}
            role="img"
            aria-label={typeof value === 'object' ? JSON.stringify(value) : String(value)}
        />
    );
}
