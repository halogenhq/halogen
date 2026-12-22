import {
    cellState,
    type CellState,
    colorClass,
    type Icon as IconName,
    type IconColumn,
    iconLabel,
    type IconSize,
} from '@halogenhq/core';
import { CircleCheckIcon, CircleXIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { forValue } from '@/components/columns/color';
import { isBlank, Placeholder } from '@/components/columns/placeholder';
import { Icon } from '@/components/icon';
import { Tip } from '@/components/patterns/tip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The contract's scale: 12, 16, 18, 20, 24 and 32 pixels.
const SIZES: Record<IconSize, string> = {
    xs: 'size-3',
    sm: 'size-4',
    md: 'size-4.5',
    lg: 'size-5',
    xl: 'size-6',
    '2xl': 'size-8',
};

// What the record's row carries for the cell (`cellState`) gives a single value an icon, a color or a tooltip of its
// own. Inside the row's link (`linked`), the icon itself shows the tooltip.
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
        <Tip
            type="label"
            text={own.tooltip}
            className="inline-flex cursor-default"
            render={linked ? <span /> : undefined}
        >
            {icon}
        </Tip>
    );
}

// An entry's `labelBooleans` names a boolean's yes or no as a label would.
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

// The icon is named by its value's label, or else by yes or no for a boolean and by the value itself.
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
    const size = SIZES[format.size ?? 'lg'];
    const named = forValue(format.labels, value)?.label;
    if (format.boolean) {
        if (typeof value !== 'boolean') return <Placeholder text={placeholder} />;
        const tone = own?.color ?? (value ? (format.trueColor ?? 'success') : (format.falseColor ?? 'gray'));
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

    // Without `icons`, the value names its icon, as an icon picker stores it.
    const self = !format.icons && typeof value === 'string' && value !== '' ? (value as IconName) : undefined;
    const name = own?.icon ?? forValue(format.icons, value)?.icon ?? self;
    if (isBlank(value) || !name) return <Placeholder text={placeholder} />;
    const tone = own?.color ?? forValue(format.colors, value)?.color;
    const label = named ?? (self ? iconLabel(self) : typeof value === 'object' ? JSON.stringify(value) : String(value));
    const icon = (hidden: boolean) => (
        <Icon
            name={name}
            missing={<Placeholder text={placeholder} />}
            className={cn(size, tone && colorClass(tone, 'text'))}
            {...iconName(label, hidden)}
        />
    );
    return labelled(icon, named, format.iconOnly);
}

// None when the text beside the icon names it.
function iconName(label: string, hidden: boolean) {
    return hidden ? { 'aria-hidden': true } : { role: 'img', 'aria-label': label };
}

// Without a label the icon alone names the value.
function labelled(icon: (hidden: boolean) => ReactNode, named: string | undefined, iconOnly?: boolean) {
    if (named === undefined) return icon(false);
    if (iconOnly) {
        return (
            <Tip
                type="label"
                text={named}
                // oxlint-disable-next-line jsx-a11y/no-noninteractive-tabindex -- the focus shows the tooltip
                render={<span tabIndex={0} />}
                className="inline-flex cursor-default rounded-sm"
            >
                {icon(false)}
            </Tip>
        );
    }
    return (
        <span className="inline-flex items-center gap-1.5">
            {icon(true)}
            <span>{named}</span>
        </span>
    );
}
