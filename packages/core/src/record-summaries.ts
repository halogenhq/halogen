/** @module @internal */

import type { Column, ColumnSummaries, IconColumn, TextColumn } from './contract.gen';
import { holdsNumbers, summarizers } from './table-summary';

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
            } else if (summarizer.kind === 'range') {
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
    const numbers = (holdsNumbers(column) || values.every((value) => typeof value === 'number')) && exactAll(values);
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
