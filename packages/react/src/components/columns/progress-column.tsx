import { cellState, formatNumber, type ProgressColumn } from '@halogenhq/core';
import { ownMaxValue, progressBar, type ProgressFormat } from '@halogenhq/core/progress';
import { isBlank } from '@halogenhq/core/table';
import { Progress, ProgressValue } from '@ui-sdk/react/progress';
import type { ColumnCellProps, RowLinkWrapper } from '@/components/columns/column-cell';
import { Placeholder } from '@/components/columns/placeholder';
import { CELL_DESCRIPTION, CELL_ITEMS } from '@/components/columns/text-column';
import { BarTrack } from '@/components/patterns/progress-bar';
import { Tip } from '@/components/patterns/tip';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

export function ProgressColumnCell({
    column,
    value,
    record,
    link,
    description,
}: ColumnCellProps<ProgressColumn> & { link?: RowLinkWrapper; description?: string }) {
    const own = cellState(record, column.name);
    let content = (
        <ProgressFigure
            format={column}
            value={value}
            max={ownMaxValue(record, column.name) ?? column.maxValue}
            label={column.label}
            placeholder={column.placeholder}
            className="w-16"
        />
    );
    if (own?.tooltip) {
        content = (
            <Tip
                text={own.tooltip}
                className="relative hit-area cursor-default text-start"
                render={link ? <span /> : undefined}
            >
                {content}
            </Tip>
        );
    }
    if (!description) return link ? link(content) : content;
    return (
        <div className={cn('inline-flex flex-col', CELL_ITEMS)}>
            {link ? link(content) : content}
            <span data-cell-description="" className={cn('text-xs text-muted-foreground', CELL_DESCRIPTION)}>
                <bdi>{description}</bdi>
            </span>
        </div>
    );
}

// The bar comes before its text, which keeps the bars of a list in line whatever their figures. Screen readers read the
// text as the bar's value, so the visible one is hidden from them. The text alone takes the baseline, which keeps it on
// the line of its row or of its label.
export function ProgressFigure({
    format,
    value,
    max,
    label,
    placeholder,
    className,
}: {
    format: ProgressFormat;
    value: unknown;
    max: unknown;
    label: string;
    placeholder?: string | null;
    className?: string;
}) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    if (isBlank(value)) return <Placeholder text={placeholder} />;
    const written = (number: unknown) => formatNumber(number, { locale }) ?? String(number);
    const bar = progressBar(value, max, format);
    if (!bar) return <span className="tabular-nums">{written(value)}</span>;
    const text = t('values.progress', { value: written(value), max: written(max) });
    return (
        <Progress
            value={bar.value}
            max={bar.max}
            aria-label={label}
            getValueLabel={() => text}
            className="inline-flex items-baseline gap-2"
        >
            <BarTrack color={bar.color} className={cn('shrink-0 self-center', className)} />
            <ProgressValue className="whitespace-nowrap tabular-nums">{text}</ProgressValue>
        </Progress>
    );
}
