import { isBlankText } from './whitespace';
import type { FilterValue, QueryBuilderProps, QueryConstraint, QueryOperator } from './contract.gen';

// Marks an operator that keeps the records its operator doesn't, as `contains.inverse`.
export const INVERSE = '.inverse';

export type Rule = { constraint: string; operator: string; value?: string | string[] };

// Any of the groups must hold.
export type OrGroups = { or: Group[] };

// All of the rules and Or groups must hold.
export type Group = (Rule | OrGroups)[];

// A month is `YYYY-MM`.
export type ValueKind = 'none' | 'text' | 'number' | 'date' | 'month' | 'year' | 'options';

export function isOr(item: Rule | OrGroups): item is OrGroups {
    return 'or' in item;
}

// The query string keys a list's items by their positions.
function positions(value: FilterValue | undefined): FilterValue[] {
    if (!value || typeof value === 'string' || Array.isArray(value)) return [];
    return Object.entries(value)
        .filter(([key]) => /^\d+$/.test(key))
        .sort(([a], [b]) => Number(a) - Number(b))
        .map(([, item]) => item);
}

// Anything but the rules that the server sent back reads as no rule.
export function readGroup(value: FilterValue | undefined): Group {
    return positions(value).flatMap((item): Group => {
        if (!item || typeof item === 'string' || Array.isArray(item)) return [];
        if ('or' in item) return [{ or: positions(item.or).map(readGroup) }];
        const { constraint, operator, value: ruleValue } = item;
        if (typeof constraint !== 'string' || typeof operator !== 'string') return [];
        const rule: Rule = { constraint, operator };
        if (typeof ruleValue === 'string' || Array.isArray(ruleValue)) rule.value = ruleValue;
        return [rule];
    });
}

// `undefined` when the group holds no rule, so that the builder doesn't filter.
export function writeGroup(group: Group): FilterValue | undefined {
    const items = group.flatMap((item): FilterValue[] => {
        if (isOr(item)) {
            const groups = item.or.map(writeGroup).filter((written) => written !== undefined);
            return groups.length ? [{ or: keyed(groups) }] : [];
        }
        const rule: Record<string, FilterValue> = { constraint: item.constraint, operator: item.operator };
        if (item.value !== undefined) rule.value = item.value;
        return [rule];
    });
    return items.length ? keyed(items) : undefined;
}

function keyed(items: FilterValue[]): FilterValue {
    return Object.fromEntries(items.map((item, position) => [String(position), item]));
}

// With the rules in its Or groups, as `maxRules` caps them.
export function countRules(group: Group): number {
    return group.reduce(
        (count, item) => count + (isOr(item) ? item.or.reduce((sum, inner) => sum + countRules(inner), 0) : 1),
        0,
    );
}

// The top group is at depth 1.
export function canNest(builder: QueryBuilderProps, depth: number): boolean {
    return depth < builder.maxDepth;
}

export function canAddRule(builder: QueryBuilderProps, group: Group): boolean {
    return countRules(group) < builder.maxRules;
}

export function splitOperator(operator: string): { operator: QueryOperator; inverse: boolean } {
    const inverse = operator.endsWith(INVERSE);
    return { operator: (inverse ? operator.slice(0, -INVERSE.length) : operator) as QueryOperator, inverse };
}

// Each operator is followed by its inverse, as `contains` and `contains.inverse`.
export function operatorsOf(constraint: QueryConstraint): string[] {
    return constraint.operators.flatMap((operator) => [operator, `${operator}${INVERSE}`]);
}

export function valueKind(constraint: QueryConstraint, operator: string): ValueKind {
    switch (splitOperator(operator).operator) {
        case 'is_true':
        case 'is_filled':
            return 'none';
        case 'is':
            return 'options';
        case 'is_min':
        case 'is_max':
            return 'number';
        case 'is_after':
        case 'is_before':
        case 'is_date':
            return 'date';
        case 'is_month':
            return 'month';
        case 'is_year':
            return 'year';
        case 'equals':
            return constraint.kind === 'number' ? 'number' : 'text';
        default:
            return 'text';
    }
}

export function newRule(constraint: QueryConstraint): Rule {
    return { constraint: constraint.name, operator: constraint.operators[0] ?? '' };
}

// The rule says enough to filter: an operator that reads no value, or a value.
export function isComplete(rule: Rule, constraint: QueryConstraint | undefined): boolean {
    if (!constraint || !operatorsOf(constraint).includes(rule.operator)) return false;
    if (valueKind(constraint, rule.operator) === 'none') return true;
    return Array.isArray(rule.value) ? rule.value.length > 0 : !isBlankText(rule.value ?? '');
}

// Drops the rules that say too little to filter, and the Or groups that they empty.
export function completeRules(group: Group, constraints: QueryConstraint[]): Group {
    return group.flatMap((item): Group => {
        if (isOr(item)) {
            const groups = item.or.map((inner) => completeRules(inner, constraints)).filter((inner) => inner.length);
            return groups.length ? [{ or: groups }] : [];
        }
        const constraint = constraints.find((candidate) => candidate.name === item.constraint);
        return isComplete(item, constraint) ? [item] : [];
    });
}
