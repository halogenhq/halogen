import type { FormValues } from './form-values';
import { isObject } from './json';
import { isBlankText } from './whitespace';
import type { Expr, FieldBase, Operand } from './contract.gen';

export type Conditions = Pick<
    FieldBase,
    'visibleWhen' | 'hiddenWhen' | 'requiredWhen' | 'disabledWhen' | 'dehydratedWhenHidden'
>;

// `required` only says whether `requiredWhen` holds. `currency` is the one that `currencyFrom` reads, while it has one.
export type FieldState = { hidden: boolean; required: boolean; disabled: boolean; currency?: string };

// An expression reads a translatable field in the form's first content locale, whichever the form shows, as the server
// does.
export function inLocale(values: FormValues, translatable: readonly string[], locale: string): FormValues {
    const read = { ...values };
    for (const name of translatable) {
        if (!Object.hasOwn(read, name)) continue;
        const translations = read[name];
        read[name] =
            isObject(translations) && Object.hasOwn(translations, locale)
                ? (translations[locale] as FormValues[string])
                : null;
    }
    return read;
}

// Agrees with every backend's evaluator on each case of `conformance/vectors/expr-cases.json`.
export function evaluate(expr: Expr, values: FormValues): boolean {
    switch (expr.op) {
        case 'isTrue':
            return read(values, expr.field) === true;
        case 'eq':
            return equals(read(values, expr.field), expr.value);
        case 'isIn': {
            const value = read(values, expr.field);
            const items: unknown[] = Array.isArray(value) ? value : [value];
            return items.some((item) => expr.values.some((candidate) => equals(item, candidate)));
        }
        case 'filled':
            return filled(read(values, expr.field));
        case 'gt':
            return compare(read(values, expr.field), operand(values, expr.than)) > 0;
        case 'gte':
            return compare(read(values, expr.field), operand(values, expr.than)) >= 0;
        case 'lt':
            return compare(read(values, expr.field), operand(values, expr.than)) < 0;
        case 'lte':
            return compare(read(values, expr.field), operand(values, expr.than)) <= 0;
        case 'contains': {
            const value = read(values, expr.field);
            return typeof value === 'string' && value.includes(expr.value);
        }
        case 'startsWith': {
            const value = read(values, expr.field);
            return typeof value === 'string' && value.startsWith(expr.value);
        }
        case 'countGt': {
            const value = read(values, expr.field);
            return Array.isArray(value) && value.length > expr.count;
        }
        case 'and':
            return expr.exprs.every((operand) => evaluate(operand, values));
        case 'or':
            return expr.exprs.some((operand) => evaluate(operand, values));
        case 'not':
            return !evaluate(expr.expr, values);
        default:
            throw new Error(`Unknown expression ${JSON.stringify(expr satisfies never)}`);
    }
}

export function fieldsRead(expr: Expr): string[] {
    if ('exprs' in expr) return expr.exprs.flatMap(fieldsRead);
    if ('expr' in expr) return fieldsRead(expr.expr);
    return 'than' in expr && 'field' in expr.than ? [expr.field, expr.than.field] : [expr.field];
}

/** @internal */
export function fieldState(field: Conditions, values: FormValues): FieldState {
    const holds = (expr: Expr | null | undefined) => (expr ? evaluate(expr, values) : undefined);
    return {
        hidden: holds(field.visibleWhen) === false || holds(field.hiddenWhen) === true,
        required: holds(field.requiredWhen) === true,
        disabled: holds(field.disabledWhen) === true,
    };
}

// A hidden or disabled field submits nothing, unless it keeps its value while hidden (`dehydratedWhenHidden`), which
// can change the other fields' conditions, so this repeats until no field's state changes: the server then reaches the
// same states from the submitted values. Conditions that read one another in a cycle, which the server refuses at boot,
// may never settle: after a round per field and one more, `unsettled` names the fields whose state the last round
// changed, in form order, as the server's `422` does, and they are disabled.
// `read` gives the values as the expressions read them, such as a translatable field's in the form's first locale.
export function resolveFields<V extends FormValues>(
    fields: ({ name: string } & Conditions)[],
    valuesWithout: (excluded: ReadonlySet<string>) => V,
    read: (values: V) => FormValues = (values) => values,
): { states: Map<string, FieldState>; values: V; unsettled: string[] } {
    let excluded = new Set<string>();
    let changed = new Set<string>();
    let states = new Map<string, FieldState>();
    for (let round = 0; round <= fields.length; round++) {
        const values = valuesWithout(excluded);
        const evaluated = read(values);
        const next = new Set<string>();
        states = new Map();
        for (const field of fields) {
            const state = fieldState(field, evaluated);
            states.set(field.name, state);
            if ((state.hidden && !field.dehydratedWhenHidden) || state.disabled) next.add(field.name);
        }
        if (next.size === excluded.size && [...next].every((name) => excluded.has(name))) {
            return { states, values, unsettled: [] };
        }
        changed = new Set([...next, ...excluded].filter((name) => next.has(name) !== excluded.has(name)));
        excluded = next;
    }
    const unsettled = [...new Set(fields.map(({ name }) => name).filter((name) => changed.has(name)))];
    for (const name of unsettled) states.set(name, { ...(states.get(name) as FieldState), disabled: true });
    return { states, values: valuesWithout(new Set([...excluded, ...unsettled])), unsettled };
}

function read(values: FormValues, field: string) {
    return Object.hasOwn(values, field) ? (values[field] ?? null) : null;
}

function operand(values: FormValues, than: Operand) {
    return 'field' in than ? read(values, than.field) : than.value;
}

// `NaN`, for which no comparison holds, unless both are numbers, or both dates or times.
function compare(a: unknown, b: unknown): number {
    const [x, y] = [number(a), number(b)];
    if (x !== null && y !== null) return x < y ? -1 : x > y ? 1 : 0;
    const [s, t] = [dateTime(a), dateTime(b)];
    if (s === null || t === null) return NaN;
    return s < t ? -1 : s > t ? 1 : 0;
}

const DECIMAL = /^-?[0-9]+(\.[0-9]+)?$/;

function number(value: unknown): number | null {
    if (typeof value === 'number') return value;
    return typeof value === 'string' && DECIMAL.test(value) ? Number(value) : null;
}

// A date, or a date and a time with optional seconds and fraction, then an optional `Z`.
const DATE_TIME = /^(\d{4}-\d{2}-\d{2})(?:T(\d{2}:\d{2})(?::(\d{2})(?:\.(\d{1,9}))?)?Z?)?$/;

// As `YYYY-MM-DDTHH:MM:SS.fffffffff`, which orders as the moments do. A date alone is its midnight.
function dateTime(value: unknown): string | null {
    const match = typeof value === 'string' ? DATE_TIME.exec(value) : null;
    if (!match) return null;
    const [, date, clock = '00:00', seconds = '00', fraction = ''] = match;
    return `${date}T${clock}:${seconds}.${fraction.padEnd(9, '0')}`;
}

function equals(a: unknown, b: unknown): boolean {
    if (typeof a === 'number' && typeof b === 'string') return DECIMAL.test(b) && Number(b) === a;
    if (typeof a === 'string' && typeof b === 'number') return equals(b, a);
    if (Array.isArray(a) || Array.isArray(b)) {
        return (
            Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((item, i) => equals(item, b[i]))
        );
    }
    if (isObject(a) && isObject(b)) {
        const keys = Object.keys(a);
        return (
            keys.length === Object.keys(b).length &&
            keys.every((key) => Object.hasOwn(b, key) && equals(a[key], b[key]))
        );
    }
    return a === b;
}

// Laravel's `filled`: not `null`, whitespace, an empty list or an empty object.
function filled(value: unknown) {
    if (value === null || value === undefined) return false;
    if (typeof value === 'string') return !isBlankText(value);
    if (Array.isArray(value)) return value.length > 0;
    if (isObject(value)) return Object.keys(value).length > 0;
    return true;
}
