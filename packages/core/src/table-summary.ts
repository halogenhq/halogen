import type {
    Column,
    ColumnSummaries,
    DateFormat,
    IconColumn,
    Summarizer,
    SummaryKind,
    TextColumn,
} from './contract.gen';
import { formatNumber } from './format';
import { formatDate } from './formatted-date';
import type { MessageKey, Translator } from './i18n';

// `named` is whether the summarizer names itself, rather than by its kind's word, which away from its column's header
// needs the column's label beside it. A count of an `IconColumn`'s icons has each value's count in `icons`, which the
// renderer draws beside the value's icon in place of `value`.
export type SummaryText = {
    kind: SummaryKind;
    label: string;
    value: string;
    named: boolean;
    icons?: { value: unknown; count: string }[];
};

// `timeZone` is the one that a summary's moments are written in.
export type SummaryOptions = { locale: string; timeZone?: string };

const KINDS: Record<SummaryKind, MessageKey> = {
    sum: 'table.summary.sum',
    average: 'table.summary.average',
    count: 'table.summary.count',
    range: 'table.summary.range',
};

// Only a `TextColumn` and an `IconColumn` have summaries.
export function summarizers(column: Column | undefined): Summarizer[] {
    return column?.component === 'TextColumn' || column?.component === 'IconColumn'
        ? ((column as TextColumn | IconColumn).summarizers ?? [])
        : [];
}

// `values` is the column's entry of `ColumnSummaries`. A sum, an average and a range are written as the column writes
// its values, between its prefix and suffix, and a count as a whole number.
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
            written = formatNumber(value ?? 0, { locale }) ?? t('table.summary.none');
        } else if (summarizer.kind === 'range') {
            const range = values?.range;
            written =
                range && (range.min !== null || range.max !== null)
                    ? t('table.summary.between', { min: write(range.min), max: write(range.max) })
                    : t('table.summary.none');
        } else {
            written = write(value);
        }
        const icons = summarizer.icons
            ? values?.icons?.map(({ value, count }) => ({
                  value,
                  count: formatNumber(count, { locale }) ?? String(count),
              }))
            : undefined;
        return {
            kind: summarizer.kind,
            label: summarizer.label ?? t(KINDS[summarizer.kind]),
            value: written,
            named: summarizer.label !== undefined,
            ...(icons ? { icons } : {}),
        };
    });
}

function valueText(column: TextColumn, value: unknown, locale: string, timeZone: string | undefined): string | null {
    if (value === null || value === undefined) return null;
    const number = formatNumber(value, { ...column.numeric, locale });
    if (number !== null && (column.numeric || typeof value === 'number')) return number;
    if (column.format && typeof value === 'string') {
        const format: DateFormat = column.format === 'since' ? 'dateTime' : column.format;
        const date = formatDate(value, {
            format,
            locale,
            timeZone: column.timezone ?? timeZone,
            dateStyle: column.dateStyle ?? undefined,
            timeStyle: column.timeStyle ?? undefined,
        });
        if (date) return date.text;
    }
    return String(value);
}
