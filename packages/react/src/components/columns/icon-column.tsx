import { cellState, type CellState, colorClass, type IconColumn, type IconSize } from '@halogenhq/core';
import { CircleCheckIcon, CircleXIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { forValue } from '@/components/columns/color';
import { isBlank, Placeholder } from '@/components/columns/placeholder';
import { Icon } from '@/components/icon';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { cn } from '@/lib/cn';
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
 * list an icon for each of its items, on one line or, with `wrap`, on as many as they take. `labels` name the values'
 * icons beside them, or on hover and focus of them with `iconOnly`. `size` sets the icons' size, medium by default.
 * What the record's row carries for the cell (`cellState`) gives a single value an icon, a color or a tooltip of its
 * own. Inside the row's link (`linked`), the icon itself shows the tooltip.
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

/**
 * How an icon column or an icon entry shows its value. Its `labels` name its values' icons, beside them or, with
 * `iconOnly`, on hover and focus of them, and an entry's `labelBooleans` names a boolean's yes or no as a label would.
 */
export type IconFormat = Pick<
    IconColumn,
    | 'boolean'
    | 'trueIcon'
    | 'falseIcon'
    | 'trueColor'
    | 'falseColor'
    | 'icons'
    | 'colors'
    | 'labels'
    | 'iconOnly'
    | 'size'
> & { labelBooleans?: boolean };

/**
 * The value's icon, in the icon and color of `own` when it has them, or `placeholder` (a dash by default). The icon is
 * named by its value's label in `format.labels`, or else by yes or no for a boolean and by the value itself; a label
 * shows beside the icon, or in a tooltip with `iconOnly`.
 */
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
    const named = forValue(format.labels, value)?.label;
    if (format.boolean) {
        if (typeof value !== 'boolean') return <Placeholder text={placeholder} />;
        const tone = own?.color ?? (value ? (format.trueColor ?? 'success') : (format.falseColor ?? 'danger'));
        const name = own?.icon ?? (value ? format.trueIcon : format.falseIcon);
        const className = cn(size, colorClass(tone, 'text'));
        const label = named ?? t(value ? 'values.true' : 'values.false');
        const Default = value ? CircleCheckIcon : CircleXIcon;
        const icon = (hidden: boolean) =>
            name ? (
                <Icon name={name} className={className} {...iconName(label, hidden)} />
            ) : (
                <Default className={className} {...iconName(label, hidden)} />
            );
        return labelled(icon, format.labelBooleans ? label : named, format.iconOnly);
    }

    const name = own?.icon ?? forValue(format.icons, value)?.icon;
    if (isBlank(value) || !name) return <Placeholder text={placeholder} />;
    const tone = own?.color ?? forValue(format.colors, value)?.color;
    const label = named ?? (typeof value === 'object' ? JSON.stringify(value) : String(value));
    const icon = (hidden: boolean) => (
        <Icon name={name} className={cn(size, tone && colorClass(tone, 'text'))} {...iconName(label, hidden)} />
    );
    return labelled(icon, named, format.iconOnly);
}

/** An icon's accessible name: `label`, or none when the text beside it names it. */
function iconName(label: string, hidden: boolean) {
    return hidden ? { 'aria-hidden': true } : { role: 'img', 'aria-label': label };
}

/**
 * The icon that `icon` draws, with its value's label `named` beside it, or in a tooltip on hover and focus of it with
 * `iconOnly`. Without a label the icon alone names the value.
 */
function labelled(icon: (hidden: boolean) => ReactNode, named: string | undefined, iconOnly?: boolean) {
    if (named === undefined) return icon(false);
    if (iconOnly) {
        return (
            <Tooltip>
                {/* oxlint-disable-next-line jsx-a11y/no-noninteractive-tabindex -- the focus shows the tooltip */}
                <TooltipTrigger render={<span tabIndex={0} />} className="inline-flex cursor-default rounded-sm">
                    {icon(false)}
                </TooltipTrigger>
                <TooltipContent>{named}</TooltipContent>
            </Tooltip>
        );
    }
    return (
        <span className="inline-flex items-center gap-1.5">
            {icon(true)}
            <span>{named}</span>
        </span>
    );
}
