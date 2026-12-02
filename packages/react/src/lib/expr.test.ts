import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { evaluate, fieldState, resolveFields, type FormValues } from '@/lib/expr';
import type { Expr } from '@/types';

type Case = { name: string; expr: Expr; values: FormValues; expected: boolean };

const fixture = new URL('../../../../crates/halogen-schema/fixtures/expr-cases.json', import.meta.url);
const { cases } = JSON.parse(readFileSync(fixture, 'utf8')) as { cases: Case[] };

describe('evaluate', () => {
    it.each(cases)('$name', ({ expr, values, expected }) => {
        expect(evaluate(expr, values)).toBe(expected);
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
        expect(fieldState({ visibleWhen: null, disabledWhen: null }, on)).toEqual({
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
    /** The values with the excluded fields left out, as a form that doesn't submit them. */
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

    it('stops when the conditions never settle', () => {
        const fields = [{ name: 'a', hiddenWhen: { op: 'filled', field: 'a' } }] satisfies Parameters<
            typeof resolveFields
        >[0];
        const rounds: number[] = [];
        resolveFields(fields, (excluded) => {
            rounds.push(excluded.size);
            return excluded.has('a') ? {} : { a: 'x' };
        });
        expect(rounds.length).toBeLessThanOrEqual(fields.length + 2);
    });
});
