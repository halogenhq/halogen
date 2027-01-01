import { describe, expect, it } from 'vitest';
import {
    canAddRule,
    canNest,
    completeRules,
    countRules,
    isComplete,
    newRule,
    operatorsOf,
    readGroup,
    splitOperator,
    valueKind,
    writeGroup,
    type Group,
    itemKey,
    replaceItem,
} from './query-builder';
import type { QueryBuilderProps, QueryConstraint } from './contract.gen';

const email: QueryConstraint = {
    name: 'email',
    label: 'Email',
    kind: 'text',
    operators: ['contains', 'starts_with', 'ends_with', 'equals'],
};
const status: QueryConstraint = {
    name: 'status',
    label: 'Status',
    kind: 'select',
    operators: ['is'],
    options: [{ value: 'pending', label: 'Pending' }],
};
const views: QueryConstraint = { name: 'views', label: 'Views', kind: 'number', operators: ['is_min', 'equals'] };
const confirmed: QueryConstraint = {
    name: 'confirmed_at',
    label: 'Confirmed',
    kind: 'date',
    operators: ['is_after', 'is_month', 'is_year', 'is_range', 'is_filled'],
};
const builder: QueryBuilderProps = { constraints: [email, status], maxRules: 3, maxDepth: 2 };

const segment: Group = [
    { constraint: 'email', operator: 'ends_with', value: '@forge.dev' },
    {
        or: [
            [{ constraint: 'status', operator: 'is', value: ['pending'] }],
            [{ constraint: 'confirmed_at', operator: 'is_filled.inverse' }],
        ],
    },
];

describe('the rules in the query string', () => {
    it('are keyed by their positions, in the order they hold', () => {
        expect(writeGroup(segment)).toEqual({
            '0': { constraint: 'email', operator: 'ends_with', value: '@forge.dev' },
            '1': {
                or: {
                    '0': { '0': { constraint: 'status', operator: 'is', value: ['pending'] } },
                    '1': { '0': { constraint: 'confirmed_at', operator: 'is_filled.inverse' } },
                },
            },
        });
        expect(writeGroup([])).toBeUndefined();
        expect(writeGroup([{ or: [[], []] }])).toBeUndefined();
    });

    it('read back as the server sent them, by position, ignoring what is not a rule', () => {
        expect(readGroup(writeGroup(segment))).toEqual(segment);
        expect(
            readGroup({
                '10': { constraint: 'email', operator: 'contains', value: 'b' },
                '2': { constraint: 'email', operator: 'contains', value: 'a' },
                x: { constraint: 'email', operator: 'contains', value: 'x' },
                '3': { constraint: 'email' },
            }),
        ).toEqual([
            { constraint: 'email', operator: 'contains', value: 'a' },
            { constraint: 'email', operator: 'contains', value: 'b' },
        ]);
        expect(readGroup(undefined)).toEqual([]);
        expect(readGroup('x')).toEqual([]);
    });
});

describe('the limits', () => {
    it('count the rules of every Or group', () => {
        expect(countRules(segment)).toBe(3);
        expect(canAddRule(builder, segment)).toBe(false);
        expect(canAddRule(builder, segment.slice(0, 1))).toBe(true);
    });

    it('nest Or groups up to the maximum depth', () => {
        expect(canNest(builder, 1)).toBe(true);
        expect(canNest(builder, 2)).toBe(false);
    });
});

describe('a rule', () => {
    it('offers each operator and its inverse', () => {
        expect(operatorsOf(views)).toEqual(['is_min', 'is_min.inverse', 'equals', 'equals.inverse']);
        expect(splitOperator('contains.inverse')).toEqual({ operator: 'contains', inverse: true });
        expect(splitOperator('is')).toEqual({ operator: 'is', inverse: false });
        expect(newRule(email)).toEqual({ constraint: 'email', operator: 'contains' });
    });

    it('takes the value its operator reads', () => {
        expect(valueKind(email, 'equals')).toBe('text');
        expect(valueKind(views, 'equals.inverse')).toBe('number');
        expect(valueKind(status, 'is')).toBe('options');
        expect(valueKind(confirmed, 'is_after')).toBe('date');
        expect(valueKind(confirmed, 'is_month')).toBe('month');
        expect(valueKind(confirmed, 'is_year')).toBe('year');
        expect(valueKind(confirmed, 'is_range.inverse')).toBe('range');
        expect(valueKind(confirmed, 'is_filled.inverse')).toBe('none');
    });

    it('filters once it says enough', () => {
        expect(isComplete({ constraint: 'email', operator: 'contains', value: ' ' }, email)).toBe(false);
        expect(isComplete({ constraint: 'email', operator: 'contains', value: 'a' }, email)).toBe(true);
        expect(isComplete({ constraint: 'email', operator: 'is_min', value: '1' }, email)).toBe(false);
        expect(isComplete({ constraint: 'status', operator: 'is', value: [] }, status)).toBe(false);
        expect(isComplete({ constraint: 'confirmed_at', operator: 'is_filled' }, confirmed)).toBe(true);
        expect(isComplete({ constraint: 'gone', operator: 'contains', value: 'a' }, undefined)).toBe(false);
    });

    it('that says too little leaves the group, with the Or groups it empties', () => {
        const constraints = [email, status, confirmed];
        expect(
            completeRules(
                [
                    { constraint: 'email', operator: 'contains' },
                    { or: [[{ constraint: 'status', operator: 'is', value: [] }]] },
                    ...segment,
                ],
                constraints,
            ),
        ).toEqual(segment);
    });
});

it('gives each item a key, which the edit of an item takes over', () => {
    const [first, second] = [{}, {}];
    const key = itemKey(first);
    expect(itemKey(first)).toBe(key);
    expect(itemKey(second)).not.toBe(key);
    const edited = { operator: 'is' };
    expect(replaceItem(first, edited)).toBe(edited);
    expect(itemKey(edited)).toBe(key);
});
