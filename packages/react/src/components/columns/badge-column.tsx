import type { ColumnCellProps } from '@/components/columns/column-cell';
import { badgeColor, color } from '@/components/columns/color';
import { isBlank, Placeholder } from '@/components/columns/placeholder';
import { Badge } from '@/components/ui/badge';

/** A badge colored by `colors[value]`, or `color` for the values `colors` doesn't name. */
export function BadgeColumnCell({ column, value }: ColumnCellProps) {
    if (isBlank(value)) return <Placeholder />;
    const text = String(value);
    const colors =
        column.colors && typeof column.colors === 'object' && !Array.isArray(column.colors) ? column.colors : {};
    const tone = color(Object.hasOwn(colors, text) ? colors[text] : undefined, color(column.color, 'gray'));

    return <Badge className={badgeColor(tone)}>{text}</Badge>;
}
