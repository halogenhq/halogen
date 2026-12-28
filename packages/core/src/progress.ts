/** @module @internal */

import type { Color, ProgressThreshold } from './contract.gen';
import { plainNumber } from './format';
import { isObject } from './json';
import { trim } from './whitespace';

// Under which a record, a row or an infolist's entry states carry what fills the bar of each progress column or entry
// whose maximum is the record's own.
const MAX_VALUES = '$maxValues';

export type ProgressFormat = { color?: Color; thresholds?: ProgressThreshold[] };

// `value` lies from 0 to `max`, whatever the text beside the bar says.
type ProgressBar = { value: number; max: number; color: Color };

// What fills the bar of the progress column or entry `name` in `values`, or `undefined` for a maximum that the record
// lacks or that its column withholds.
export function ownMaxValue(values: Readonly<Record<string, unknown>>, name: string): unknown {
    const maxValues = values[MAX_VALUES];
    return isObject(maxValues) ? maxValues[name] : undefined;
}

// The bar of `value` toward `max`, numbers or the text of exact ones, or null for a value that is no number and for a
// maximum of zero or less, whose value shows alone. A value above the maximum fills the bar and one below zero leaves it
// empty.
export function progressBar(
    value: unknown,
    max: unknown,
    { color, thresholds }: ProgressFormat = {},
): ProgressBar | null {
    const [current, full] = [readNumber(value), readNumber(max)];
    if (current === null || full === null || full <= 0) return null;
    const reached = thresholds
        ?.filter(({ from }) => Math.max(current, 0) * 100 >= from * full)
        .reduce((highest, threshold) => (threshold.from > highest.from ? threshold : highest), { from: -1, color });
    const unset = !thresholds?.length && current >= full ? 'success' : 'primary';
    return {
        value: Math.min(Math.max(current, 0), full),
        max: full,
        color: reached?.color ?? color ?? unset,
    };
}

function readNumber(value: unknown): number | null {
    const text = typeof value === 'string' ? trim(value) : '';
    const number = typeof value === 'number' ? value : text ? plainNumber(text) : NaN;
    return Number.isFinite(number) ? number : null;
}
