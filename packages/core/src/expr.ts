import type { Expr, FieldBase, Operand } from './schema.gen';

/**
 * A form's live values by field name, as the form would submit them. A field that submits nothing reads as
 * `null`, and so does a name that is not a field.
 */
export type FormValues = Record<string, unknown>;

/** The props that make a field respond to the form's values. */
export type Conditions = Pick<
    FieldBase,
    'visibleWhen' | 'hiddenWhen' | 'requiredWhen' | 'disabledWhen' | 'dehydratedWhenHidden'
>;

/** What a field's conditions make of it: `required` only says whether `requiredWhen` holds. */
export type FieldState = { hidden: boolean; required: boolean; disabled: boolean };

/**
 * Whether `expr` holds over `values`. It agrees with the server's evaluator on every case of
 * `crates/halogen-schema/fixtures/expr-cases.json`, so keep the two in step.
 */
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

export function fieldState(field: Conditions, values: FormValues): FieldState {
    const holds = (expr: Expr | null | undefined) => (expr ? evaluate(expr, values) : undefined);
    return {
        hidden: holds(field.visibleWhen) === false || holds(field.hiddenWhen) === true,
        required: holds(field.requiredWhen) === true,
        disabled: holds(field.disabledWhen) === true,
    };
}

/**
 * The state of every field, and the values the form submits with it. A hidden or disabled field submits nothing,
 * unless it keeps its value while hidden (`dehydratedWhenHidden`), which can change the other fields' conditions, so
 * this repeats until no field's state changes: the server then reaches the same states from the submitted values. `valuesWithout` gives the values that the form submits when
 * the named fields submit nothing.
 *
 * Conditions that read one another in a cycle, such as a field hidden while it is filled, may never settle, and the
 * server rejects them when the panel boots. When a round per field, and one more, leave some field's state still
 * changing, `unsettled` names the fields whose state the last round changed, in form order, as the server's `422`
 * names them. Those fields are then disabled and submit nothing, rather than keep whichever state the last round
 * left.
 */
export function resolveFields<V extends FormValues>(
    fields: ({ name: string } & Conditions)[],
    valuesWithout: (excluded: ReadonlySet<string>) => V,
): { states: Map<string, FieldState>; values: V; unsettled: string[] } {
    let excluded = new Set<string>();
    let changed = new Set<string>();
    let states = new Map<string, FieldState>();
    for (let round = 0; round <= fields.length; round++) {
        const values = valuesWithout(excluded);
        const next = new Set<string>();
        states = new Map();
        for (const field of fields) {
            const state = fieldState(field, values);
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

/** What `than` reads: its value, or another field's. */
function operand(values: FormValues, than: Operand) {
    return 'field' in than ? read(values, than.field) : than.value;
}

/**
 * How `a` compares with `b`, as a negative number, zero or a positive one: as numbers when both are, as dates and times
 * when both are, and otherwise `NaN`, for which no comparison holds.
 */
function compare(a: unknown, b: unknown): number {
    const [x, y] = [number(a), number(b)];
    if (x !== null && y !== null) return x < y ? -1 : x > y ? 1 : 0;
    const [s, t] = [dateTime(a), dateTime(b)];
    if (s === null || t === null) return NaN;
    return s < t ? -1 : s > t ? 1 : 0;
}

/** A string that writes a number in plain decimal, which equals that number. */
const DECIMAL = /^-?[0-9]+(\.[0-9]+)?$/;

/** A number, or a string that writes one in plain decimal. */
function number(value: unknown): number | null {
    if (typeof value === 'number') return value;
    return typeof value === 'string' && DECIMAL.test(value) ? Number(value) : null;
}

/** A date, or a date and a time with seconds and their fraction optionally, then `Z` optionally. */
const DATE_TIME = /^(\d{4}-\d{2}-\d{2})(?:T(\d{2}:\d{2})(?::(\d{2})(?:\.(\d{1,9}))?)?Z?)?$/;

/** A date or a date and time as `YYYY-MM-DDTHH:MM:SS.fffffffff`, which orders as they do. A date alone is its midnight. */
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

/** Unicode's White_Space, which Rust's `str::trim` also strips. JavaScript's `trim` differs on U+0085 and U+FEFF. */
const BLANK = /^[\t\n\v\f\r \u0085\u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000]*$/;

/** Laravel's `filled`: not `null`, whitespace, an empty list or an empty object. */
function filled(value: unknown) {
    if (value === null || value === undefined) return false;
    if (typeof value === 'string') return !BLANK.test(value);
    if (Array.isArray(value)) return value.length > 0;
    if (isObject(value)) return Object.keys(value).length > 0;
    return true;
}

function isObject(value: unknown): value is Record<string, unknown> {
    return typeof value === 'object' && value !== null && !Array.isArray(value);
}
