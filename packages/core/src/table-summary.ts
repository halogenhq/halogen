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

type Summary = ColumnSummaries[string];

// The summaries of `records`, those that a client-side table holds after its search in the browser, as the server reads
// them over a page: a count of the values that aren't empty, an exact sum, `0` without any, an average of the values,
// exact and rounded half away from zero at their scale for decimals, and the smallest and the largest value.
export function summarizeRecords(columns: Column[], records: readonly Record<string, unknown>[]): ColumnSummaries {
    const summaries: ColumnSummaries = {};
    for (const column of columns) {
        const kinds = summarizers(column);
        if (kinds.length === 0) continue;
        const values = records
            .map((record) => record[column.name])
            .filter((value) => value !== null && value !== undefined);
        const summary: Summary = {};
        for (const summarizer of kinds) {
            if (summarizer.kind === 'count') {
                summary.count = values.length;
                if (summarizer.icons) summary.icons = iconCounts(column as IconColumn, values);
            } else if (summarizer.kind === 'sum') {
                summary.sum = sum(values);
            } else if (summarizer.kind === 'average') {
                summary.average = average(values);
            } else {
                summary.range = range(column, values);
            }
        }
        summaries[column.name] = summary;
    }
    return summaries;
}

function iconCounts(column: IconColumn, values: unknown[]): { value: unknown; count: number }[] {
    const shown = column.boolean ? [true, false] : (column.icons ?? []).map((icon) => icon.value);
    return shown.map((value) => ({
        value,
        count: values.filter((held) => JSON.stringify(held) === JSON.stringify(value)).length,
    }));
}

// A number as whole units at its scale, from a JavaScript number or the text that a `Decimal` or a large whole number
// comes as. A number that only an exponent writes, which no column holds as text, has none.
type Exact = { units: bigint; scale: number };

function exact(value: unknown): Exact | null {
    const text = typeof value === 'number' ? (Number.isFinite(value) ? String(value) : '') : String(value).trim();
    const match = /^(-?)(\d+)(?:\.(\d+))?$/.exec(text);
    if (!match) return null;
    const fraction = match[3] ?? '';
    return { units: BigInt(`${match[1]}${match[2]}${fraction}`), scale: fraction.length };
}

function scaled({ units, scale }: Exact, to: number): bigint {
    return units * 10n ** BigInt(to - scale);
}

function written(units: bigint, scale: number): string {
    const negative = units < 0n;
    const digits = (negative ? -units : units).toString().padStart(scale + 1, '0');
    const whole = scale === 0 ? digits : `${digits.slice(0, -scale)}.${digits.slice(-scale)}`;
    return negative ? `-${whole}` : whole;
}

// A whole number past what a JavaScript number holds stays text, as the server writes it, and so does any sum of text.
function asWire(units: bigint, scale: number, isText: boolean): number | string {
    const text = written(units, scale);
    if (
        isText ||
        (scale === 0 && (units > BigInt(Number.MAX_SAFE_INTEGER) || units < -BigInt(Number.MAX_SAFE_INTEGER)))
    )
        return text;
    return Number(text);
}

function exactAll(values: unknown[]): { numbers: Exact[]; scale: number; isText: boolean } | null {
    const numbers: Exact[] = [];
    for (const value of values) {
        const number = exact(value);
        if (!number) return null;
        numbers.push(number);
    }
    return {
        numbers,
        scale: Math.max(0, ...numbers.map((number) => number.scale)),
        isText: values.some((value) => typeof value === 'string'),
    };
}

function sum(values: unknown[]): number | string | null {
    const all = exactAll(values);
    if (!all) return values.reduce<number>((total, value) => total + Number(value), 0);
    const total = all.numbers.reduce((total, number) => total + scaled(number, all.scale), 0n);
    return asWire(total, all.scale, all.isText);
}

// A decimal's average keeps its scale, as the server's does. Whole numbers and floats average as a float.
function average(values: unknown[]): number | string | null {
    if (values.length === 0) return null;
    const all = exactAll(values);
    if (!all) return values.reduce<number>((total, value) => total + Number(value), 0) / values.length;
    const total = all.numbers.reduce((total, number) => total + scaled(number, all.scale), 0n);
    if (all.scale === 0 || !all.isText) return Number(written(total, all.scale)) / values.length;
    const count = BigInt(values.length);
    const half = (total < 0n ? -total : total) * 2n + count;
    const rounded = half / (2n * count);
    return written(total < 0n ? -rounded : rounded, all.scale);
}

// Numbers compare by value, a date's or a moment's column by time, and text as the browser sorts it, without case.
function range(column: Column, values: unknown[]): { min: number | string | null; max: number | string | null } {
    if (values.length === 0) return { min: null, max: null };
    const text = column as TextColumn;
    const numbers = (text.numeric || values.every((value) => typeof value === 'number')) && exactAll(values);
    const compare = (a: unknown, b: unknown): number => {
        if (numbers) {
            const [x, y] = [exact(a), exact(b)] as [Exact, Exact];
            const scale = Math.max(x.scale, y.scale);
            const difference = scaled(x, scale) - scaled(y, scale);
            return difference === 0n ? 0 : difference < 0n ? -1 : 1;
        }
        if (typeof a === 'number' && typeof b === 'number') return a - b;
        if (text.format) {
            const [x, y] = [Date.parse(String(a)), Date.parse(String(b))];
            if (!Number.isNaN(x) && !Number.isNaN(y)) return x - y;
        }
        const [x, y] = [String(a).toLowerCase(), String(b).toLowerCase()];
        return x < y ? -1 : x > y ? 1 : 0;
    };
    let [min, max] = [values[0], values[0]];
    for (const value of values) {
        if (compare(value, min) < 0) min = value;
        if (compare(value, max) > 0) max = value;
    }
    return { min: min as number | string, max: max as number | string };
}
