import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { evaluate, fieldState, inLocale, resolveFields, type FieldState } from './expr';
import type { FormValues } from './form-values';
import type { Expr } from './contract.gen';

type Case = {
    name: string;
    expr: Expr;
    values: FormValues;
    translatable?: string[];
    locale?: string;
    expected: boolean;
};

type StateCase = {
    name: string;
    fields: Parameters<typeof resolveFields>[0];
    values: FormValues;
    excluded?: string[];
    required?: string[];
    unsettled?: string[];
};

const vector = (name: string) => readFileSync(new URL(`../../../conformance/vectors/${name}`, import.meta.url), 'utf8');
const { cases } = JSON.parse(vector('expr-cases.json')) as { cases: Case[] };
const { cases: stateCases } = JSON.parse(vector('field-state-cases.json')) as { cases: StateCase[] };

describe('evaluate', () => {
    it.each(cases)('$name', ({ expr, values, translatable = [], locale = '', expected }) => {
        expect(evaluate(expr, inLocale(values, translatable, locale))).toBe(expected);
    });

    it('reads an undefined value as null', () => {
        expect(evaluate({ op: 'eq', field: 'status', value: null }, { status: undefined })).toBe(true);
        expect(evaluate({ op: 'filled', field: 'status' }, { status: undefined })).toBe(false);
    });

    it("doesn't read inherited properties", () => {
        expect(evaluate({ op: 'filled', field: 'toString' }, {})).toBe(false);
    });
});

describe('fieldState', () => {
    const published = { op: 'isTrue', field: 'published' } as const;

    it('leaves a field without conditions as it is', () => {
        expect(fieldState({}, {})).toEqual({ hidden: false, required: false, disabled: false });
    });

    it('applies each condition', () => {
        const on = { published: true };
        expect(fieldState({ visibleWhen: published }, on).hidden).toBe(false);
        expect(fieldState({ visibleWhen: published }, {}).hidden).toBe(true);
        expect(fieldState({ hiddenWhen: published }, on).hidden).toBe(true);
        expect(fieldState({ hiddenWhen: published }, {}).hidden).toBe(false);
        expect(fieldState({ requiredWhen: published }, on).required).toBe(true);
        expect(fieldState({ disabledWhen: published }, on).disabled).toBe(true);
        expect(fieldState({}, on)).toEqual({
            hidden: false,
            required: false,
            disabled: false,
        });
    });

    it('hides a field when either visibility condition says so', () => {
        const draft = { op: 'eq', field: 'status', value: 'draft' } as const;
        const field = { visibleWhen: published, hiddenWhen: draft };
        expect(fieldState(field, { published: true, status: 'review' }).hidden).toBe(false);
        expect(fieldState(field, { published: true, status: 'draft' }).hidden).toBe(true);
    });
});

describe('resolveFields', () => {
    // As a form that doesn't submit the excluded fields.
    const without = (values: FormValues) => (excluded: ReadonlySet<string>) =>
        Object.fromEntries(Object.entries(values).filter(([name]) => !excluded.has(name)));

    it('hides the fields that depend on a hidden field', () => {
        const fields = [
            { name: 'published' },
            { name: 'published_at', visibleWhen: { op: 'isTrue', field: 'published' } },
            { name: 'notify', visibleWhen: { op: 'filled', field: 'published_at' } },
        ] satisfies Parameters<typeof resolveFields>[0];
        const { states, values } = resolveFields(
            fields,
            without({ published: false, published_at: '2026-12-02', notify: true }),
        );
        expect(states.get('published_at')?.hidden).toBe(true);
        expect(states.get('notify')?.hidden).toBe(true);
        expect(values).toEqual({ published: false });

        const shown = resolveFields(fields, without({ published: true, published_at: '2026-12-02', notify: true }));
        expect([...shown.states.values()].some((state) => state.hidden)).toBe(false);
        expect(shown.values).toEqual({ published: true, published_at: '2026-12-02', notify: true });
    });

    it('reads a disabled field as null', () => {
        const fields = [
            { name: 'locked' },
            { name: 'slug', disabledWhen: { op: 'isTrue', field: 'locked' } },
            { name: 'note', requiredWhen: { op: 'filled', field: 'slug' } },
        ] satisfies Parameters<typeof resolveFields>[0];
        const { states, values } = resolveFields(fields, without({ locked: true, slug: 'hello', note: '' }));
        expect(states.get('slug')).toEqual({ hidden: false, required: false, disabled: true });
        expect(states.get('note')?.required).toBe(false);
        expect(values).toEqual({ locked: true, note: '' });
    });

    it('reaches the same states from the values it submits', () => {
        const fields = [
            { name: 'a', hiddenWhen: { op: 'isTrue', field: 'b' } },
            { name: 'b', visibleWhen: { op: 'not', expr: { op: 'filled', field: 'c' } } },
            { name: 'c' },
        ] satisfies Parameters<typeof resolveFields>[0];
        const first = resolveFields(fields, without({ a: 'x', b: true, c: 'y' }));
        const again = resolveFields(fields, without(first.values));
        expect(again.states).toEqual(first.states);
        expect(first.values).toEqual({ a: 'x', c: 'y' });
    });

    it.each(stateCases)('$name', ({ fields, values, excluded, required, unsettled }) => {
        const result = resolveFields(fields, without(values));
        const names = (holds: (state: FieldState) => boolean) =>
            fields.map(({ name }) => name).filter((name) => holds(result.states.get(name) as FieldState));
        if (unsettled) {
            expect(result.unsettled).toEqual(unsettled);
        } else {
            expect(result.unsettled).toEqual([]);
            expect(names((state) => state.hidden || state.disabled)).toEqual(excluded);
            expect(names((state) => state.required)).toEqual(required);
        }
    });

    it('leaves out and disables the fields whose conditions never settle', () => {
        const fields = [{ name: 'a', hiddenWhen: { op: 'filled', field: 'a' } }, { name: 'b' }] satisfies Parameters<
            typeof resolveFields
        >[0];
        const rounds: number[] = [];
        const { states, values, unsettled } = resolveFields(fields, (excluded) => {
            rounds.push(excluded.size);
            return without({ a: 'x', b: 'y' })(excluded);
        });
        expect(unsettled).toEqual(['a']);
        expect(states.get('a')?.disabled).toBe(true);
        expect(values).toEqual({ b: 'y' });
        expect(rounds.length).toBe(fields.length + 2);
    });
});
