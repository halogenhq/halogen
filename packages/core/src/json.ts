import { isBlankText } from './whitespace';

/** @internal */
export function isObject(value: unknown): value is Record<string, unknown> {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** @internal */
export function sameJson(a: unknown, b: unknown): boolean {
    return a === b || JSON.stringify(a) === JSON.stringify(b);
}

// By identity, so that a list picked anew from the same values counts as the same one.
/** @internal */
export function sameItems(a: readonly unknown[], b: readonly unknown[]): boolean {
    return a.length === b.length && a.every((item, index) => Object.is(item, b[index]));
}

// Only the values whose identity differs are compared as JSON, whatever the order of the names.
export function sameValues(a: Record<string, unknown>, b: Record<string, unknown>): boolean {
    return Object.keys({ ...a, ...b }).every((name) => sameJson(a[name], b[name]));
}

// A list would come back as an object of its items, so a caller keeps it as a value of a record.
/** @internal */
export type KeptRecord = object & { [Symbol.iterator]?: never };

// `previous` when `next` reads the same, and otherwise `next` with the values that stayed the same taken from
// `previous`, so that what compares by identity sees only what changed.
/** @internal */
export function keepSame<T extends KeptRecord>(previous: T | undefined, next: T): T {
    if (!previous) return next;
    const keys = Object.keys(next) as (keyof T)[];
    const kept = { ...next };
    let isSame = keys.length === Object.keys(previous).length;
    for (const key of keys) {
        if (Object.hasOwn(previous, key) && sameJson(previous[key], next[key])) kept[key] = previous[key];
        else isSame = false;
    }
    return isSame ? previous : kept;
}

// A pair of text of a key-value field, as a list of pairs holds it.
export type KeyValuePair = [key: string, value: string];

// A key-value field's pairs: a list's in its order, or an object's in the order of its keys.
/** @internal */
export function keyValuePairs(value: unknown): KeyValuePair[] {
    const entries = Array.isArray(value) ? value.filter(isPair) : isObject(value) ? Object.entries(value) : [];
    return entries.map(([key, text]) => [key, pairText(text)]);
}

// Whether a pair holds a list or an object, which reads as its JSON and which no text edits.
/** @internal */
export function holdsNested(value: unknown): boolean {
    const values = Array.isArray(value)
        ? value.filter(isPair).map(([, held]) => held)
        : isObject(value)
          ? Object.values(value)
          : [];
    return values.some((held) => typeof held === 'object' && held !== null);
}

// What keeps each pair from being saved as it is typed: a key that another has too, or a text without a key.
/** @internal */
export function keyFaults(pairs: KeyValuePair[]): ('repeated' | 'missing' | null)[] {
    return pairs.map(([key, text], index) => {
        if (isBlankText(key)) return isBlankText(text) ? null : 'missing';
        return pairs.some(([other], at) => at !== index && other === key) ? 'repeated' : null;
    });
}

// The value of the pairs that have a key, each key once with its last pair's value, at its first pair's place: a list
// where the field keeps the pairs' order, and an object otherwise.
/** @internal */
export function keyValueOf(pairs: KeyValuePair[], ordered: boolean): KeyValuePair[] | Record<string, string> {
    const kept = new Map(pairs.filter(([key]) => !isBlankText(key)));
    return ordered ? [...kept] : Object.fromEntries(kept);
}

function pairText(value: unknown): string {
    if (value === null || value === undefined) return '';
    return typeof value === 'object' ? JSON.stringify(value) : String(value);
}

function isPair(item: unknown): item is [string, unknown] {
    return Array.isArray(item) && item.length === 2 && typeof item[0] === 'string';
}
