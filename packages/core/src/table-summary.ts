import type { Column, ColumnSummaries, DateFormat, Summarizer, SummaryKind, TextColumn } from './contract.gen';
import { formatDate, formatNumber } from './format';
import type { MessageKey, Translator } from './i18n';

/** A summary of a column as the table's footer or a group's row shows it: its heading and its value, written out. */
export type SummaryText = { kind: SummaryKind; label: string; value: string };

/** Where a summary's value is written: the page's formatting locale, and the time zone of its moments. */
export type SummaryOptions = { locale: string; timeZone?: string };

const KINDS: Record<SummaryKind, MessageKey> = {
    sum: 'table.summary.sum',
    average: 'table.summary.average',
    count: 'table.summary.count',
    range: 'table.summary.range',
};

/** The summaries of `column`, a `TextColumn`'s, in its order. Another column has none. */
export function summarizers(column: Column | undefined): Summarizer[] {
    return column?.component === 'TextColumn' ? ((column as TextColumn).summarizers ?? []) : [];
}

/**
 * The summaries of `column` over one scope's `values`, the column's entry of `ColumnSummaries`, each headed by its
 * label or its kind's word, and written as the column writes its values: a sum, an average and a range in its number
 * format or its date format, between its prefix and suffix, and a count as a whole number. A summary of no values
 * reads as the catalog's word for none.
 */
export function summaryTexts(
    column: Column,
    values: ColumnSummaries[string] | undefined,
    t: Translator,
    options: SummaryOptions,
): SummaryText[] {
    const text = column as TextColumn;
    return summarizers(column).map((summarizer) => {
        const locale = summarizer.locale ?? text.numeric?.locale ?? options.locale;
        const write = (value: unknown) => {
            const written = valueText(text, value, locale, options.timeZone);
            return written === null ? t('table.summary.none') : `${text.prefix ?? ''}${written}${text.suffix ?? ''}`;
        };
        const value = values?.[summarizer.kind];
        let written: string;
        if (summarizer.kind === 'count') {
            written = formatNumber(value ?? 0, { locale }, locale) ?? t('table.summary.none');
        } else if (summarizer.kind === 'range') {
            const range = values?.range;
            written =
                range && (range.min !== null || range.max !== null)
                    ? t('table.summary.between', { min: write(range.min), max: write(range.max) })
                    : t('table.summary.none');
        } else {
            written = write(value);
        }
        return { kind: summarizer.kind, label: summarizer.label ?? t(KINDS[summarizer.kind]), value: written };
    });
}

/** A value of the column as text: a number in its number format, a moment in its date format, or text as it is. */
function valueText(column: TextColumn, value: unknown, locale: string, timeZone: string | undefined): string | null {
    if (value === null || value === undefined) return null;
    const number = formatNumber(value, { ...column.numeric, locale }, locale);
    if (number !== null && (column.numeric || typeof value === 'number')) return number;
    if (column.format && typeof value === 'string') {
        const format: DateFormat = column.format === 'since' ? 'dateTime' : column.format;
        const date = formatDate(format, value, {
            locale,
            timeZone: column.timezone ?? timeZone,
            dateStyle: column.dateStyle ?? undefined,
            timeStyle: column.timeStyle ?? undefined,
        });
        if (date) return date.text;
    }
    return String(value);
}
