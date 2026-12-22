import { chartColor, formatNumber, type Color, type SparklineColumn } from '@halogenhq/core';
import { sparkline } from '@halogenhq/core/sparkline';
import { awaitsLazyState } from '@halogenhq/core/table';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { LazyPlaceholder, Placeholder } from '@/components/columns/placeholder';
import { Sparkline } from '@/components/patterns/sparkline';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

export function SparklineColumnCell({ column, value, record }: ColumnCellProps<SparklineColumn>) {
    if (awaitsLazyState(column, record)) return <LazyPlaceholder label={column.label} />;
    return <SparklineFigure value={value} color={column.color} placeholder={column.placeholder} className="h-5 w-24" />;
}

export function SparklineFigure({
    value,
    color,
    placeholder,
    className,
}: {
    value: unknown;
    color?: Color;
    placeholder?: string | null;
    className?: string;
}) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const line = sparkline(value);
    if (!line) return <Placeholder text={placeholder} />;
    const written = (number: number) => formatNumber(number, { locale }) ?? String(number);
    const label = t('values.sparkline', {
        min: written(line.min),
        max: written(line.max),
        last: written(line.last),
    });
    return (
        <Sparkline points={line.points} color={chartColor(color ?? 'primary', 0)} label={label} className={className} />
    );
}
