import { cellState, type CellState, type IconColumn, type IconSize } from '@halogenhq/core';
import { cn } from 'cn';
import { CircleCheckIcon, CircleXIcon } from 'lucide-react';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { forValue, textColor } from '@/components/columns/color';
import { isBlank, Placeholder } from '@/components/columns/placeholder';
import { Icon } from '@/components/icon';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTranslator } from '@/lib/i18n';

const SIZES: Record<IconSize, string> = {
    xs: 'size-3',
    sm: 'size-4',
    md: 'size-5',
    lg: 'size-6',
    xl: 'size-7',
    '2xl': 'size-8',
};

/**
 * A `boolean` column shows `true` as `trueIcon` (a check) in `trueColor` (success) and `false` as `falseIcon`
 * (a cross) in `falseColor` (danger). Any other shows the icon that `icons[value]` names, in `colors[value]`, and a
 * list an icon for each of its items, on one line or, with `wrap`, on as many as they take. `size` sets the icons'
 * size, medium by default. What the record's row carries for the cell (`cellState`) gives a single value an icon, a
 * color or a tooltip of its own. Inside the row's link (`linked`), the icon itself shows the tooltip.
 */
export function IconColumnCell({ column, value, record, linked }: ColumnCellProps<IconColumn> & { linked?: boolean }) {
    if (Array.isArray(value) && !column.boolean) {
        if (!value.length) return <Placeholder />;
        return (
            <span className={cn('inline-flex items-center gap-1', column.wrap && 'flex-wrap')}>
                {value.map((item, index) => (
                    <IconValue key={index} format={column} value={item} />
                ))}
            </span>
        );
    }
    const own = cellState(record, column.name);
    const icon = <IconValue format={column} value={value} own={own} />;
    if (!own?.tooltip) return icon;
    return (
        <Tooltip>
            <TooltipTrigger className="inline-flex cursor-default" render={linked ? <span /> : undefined}>
                {icon}
            </TooltipTrigger>
            <TooltipContent>{own.tooltip}</TooltipContent>
        </Tooltip>
    );
}

/** How an icon column or an icon entry shows its value. */
export type IconFormat = Pick<
    IconColumn,
    'boolean' | 'trueIcon' | 'falseIcon' | 'trueColor' | 'falseColor' | 'icons' | 'colors' | 'size'
>;

/** The value's icon, in the icon and color of `own` when it has them, or `placeholder` (a dash by default). */
export function IconValue({
    format,
    value,
    own,
    placeholder,
}: {
    format: IconFormat;
    value: unknown;
    own?: CellState;
    placeholder?: string | null;
}) {
    const t = useTranslator();
    const size = SIZES[format.size ?? 'md'];
    if (format.boolean) {
        if (typeof value !== 'boolean') return <Placeholder text={placeholder} />;
        const tone = own?.color ?? (value ? (format.trueColor ?? 'success') : (format.falseColor ?? 'danger'));
        const name = own?.icon ?? (value ? format.trueIcon : format.falseIcon);
        const className = cn(size, textColor(tone));
        const label = t(value ? 'values.true' : 'values.false');
        if (name) return <Icon name={name} className={className} role="img" aria-label={label} />;
        const Default = value ? CircleCheckIcon : CircleXIcon;
        return <Default className={className} role="img" aria-label={label} />;
    }

    const name = own?.icon ?? forValue(format.icons, value)?.icon;
    if (isBlank(value) || !name) return <Placeholder text={placeholder} />;
    const tone = own?.color ?? forValue(format.colors, value)?.color;
    return (
        <Icon
            name={name}
            className={cn(size, tone && textColor(tone))}
            role="img"
            aria-label={typeof value === 'object' ? JSON.stringify(value) : String(value)}
        />
    );
}
