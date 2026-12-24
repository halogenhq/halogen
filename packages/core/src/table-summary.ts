import type {
    RecordGroup,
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
    // Tells the summaries of one column apart: the kind, with a custom summary's name.
    key: string;
    label: string;
    value: string;
    named: boolean;
    icons?: { value: unknown; count: string }[];
};

// `timeZone` is the one that a summary's moments are written in.
export type SummaryOptions = { locale: string; timeZone?: string };

// A custom summary comes with its label.
const KINDS: Record<Exclude<SummaryKind, 'custom'>, MessageKey> = {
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

// `values` is the column's entry of `ColumnSummaries`. A sum, an average, a range and a custom summary's number or moment
// are written as the column writes its values, between its prefix and suffix, a count as a whole number, and a custom
// summary's text as it is.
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
        let written: string;
        if (summarizer.kind === 'custom') {
            const value = values?.custom?.[summarizer.name ?? ''];
            written = summarizer.plain && typeof value === 'string' ? value : write(value);
        } else if (summarizer.kind === 'count') {
            const value = values?.count;
            written = formatNumber(value ?? 0, { locale }) ?? t('table.summary.none');
        } else if (summarizer.kind === 'range') {
            const range = values?.range;
            written =
                range && (range.min !== null || range.max !== null)
                    ? t('table.summary.between', { min: write(range.min), max: write(range.max) })
                    : t('table.summary.none');
        } else {
            written = write(values?.[summarizer.kind]);
        }
        const icons = summarizer.icons
            ? values?.icons?.map(({ value, count }) => ({
                  value,
                  count: formatNumber(count, { locale }) ?? String(count),
              }))
            : undefined;
        return {
            kind: summarizer.kind,
            key: summarizer.kind + (summarizer.name ?? ''),
            label: summarizer.label ?? summarizer.name ?? t(KINDS[summarizer.kind as keyof typeof KINDS]),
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

// Where a group's summaries of the columns `summarized` show. A single column's fits the group's heading, and a
// collapsed group shows nothing but its heading. Without a column in view, a row would show its heading alone.
export function groupSummaryPlace(
    group: Pick<RecordGroup, 'summaries'>,
    summarized: Column[],
    collapsed: boolean,
): 'heading' | 'row' | null {
    if (summarized.length === 0 || Object.keys(group.summaries ?? {}).length === 0) return null;
    return summarized.length === 1 || collapsed ? 'heading' : 'row';
}
