import { isBlankText } from './whitespace';
import type { FilterValue, QueryBuilderProps, QueryConstraint, QueryOperator } from './contract.gen';

/** The suffix of an operator that keeps the records its operator doesn't, as `contains.inverse`. */
export const INVERSE = '.inverse';

/** A rule of a query builder: a constraint, its operator, inverted or not, and the value the operator reads. */
export type Rule = { constraint: string; operator: string; value?: string | string[] };

/** Groups of rules of which any must hold. */
export type OrGroups = { or: Group[] };

/** Rules and Or groups, all of which must hold. */
export type Group = (Rule | OrGroups)[];

/** What a rule's value is: none, text, a number, a day, a month (`YYYY-MM`), a year, or some of the options. */
export type ValueKind = 'none' | 'text' | 'number' | 'date' | 'month' | 'year' | 'options';

/** Whether `item` is a group's Or groups rather than a rule. */
export function isOr(item: Rule | OrGroups): item is OrGroups {
    return 'or' in item;
}

/** The values of `value`'s fields in the order of their positions, which the query string keys them by. */
function positions(value: FilterValue | undefined): FilterValue[] {
    if (!value || typeof value === 'string' || Array.isArray(value)) return [];
    return Object.entries(value)
        .filter(([key]) => /^\d+$/.test(key))
        .sort(([a], [b]) => Number(a) - Number(b))
        .map(([, item]) => item);
}

/** The rules that a query builder's value holds, as the server sent them back. Anything else reads as no rule. */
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

/**
 * The value that sends `group` in the query string: its rules and groups keyed by their positions, as the server
 * reads them, or `undefined` when the group holds no rule, so that the builder doesn't filter.
 */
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

/** How many rules `group` holds, in its Or groups too, which the builder's `maxRules` caps. */
export function countRules(group: Group): number {
    return group.reduce(
        (count, item) => count + (isOr(item) ? item.or.reduce((sum, inner) => sum + countRules(inner), 0) : 1),
        0,
    );
}

/** Whether a group at `depth`, the top one being 1, may hold Or groups under the builder's `maxDepth`. */
export function canNest(builder: QueryBuilderProps, depth: number): boolean {
    return depth < builder.maxDepth;
}

/** Whether `group` may take another rule under the builder's `maxRules`. */
export function canAddRule(builder: QueryBuilderProps, group: Group): boolean {
    return countRules(group) < builder.maxRules;
}

/** An operator without its inverse suffix, and whether it is inverted. */
export function splitOperator(operator: string): { operator: QueryOperator; inverse: boolean } {
    const inverse = operator.endsWith(INVERSE);
    return { operator: (inverse ? operator.slice(0, -INVERSE.length) : operator) as QueryOperator, inverse };
}

/** The operators that a rule on `constraint` offers, each followed by its inverse, as `contains` and `contains.inverse`. */
export function operatorsOf(constraint: QueryConstraint): string[] {
    return constraint.operators.flatMap((operator) => [operator, `${operator}${INVERSE}`]);
}

/** What the value of a rule on `constraint` with `operator` is. */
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

/** A new rule on `constraint`, with its first operator and no value. */
export function newRule(constraint: QueryConstraint): Rule {
    return { constraint: constraint.name, operator: constraint.operators[0] ?? '' };
}

/** Whether a rule says enough to filter: an operator that reads no value, or a value. */
export function isComplete(rule: Rule, constraint: QueryConstraint | undefined): boolean {
    if (!constraint || !operatorsOf(constraint).includes(rule.operator)) return false;
    if (valueKind(constraint, rule.operator) === 'none') return true;
    return Array.isArray(rule.value) ? rule.value.length > 0 : !isBlankText(rule.value ?? '');
}

/** `group` without its rules that say too little to filter, and the Or groups that they empty. */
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
