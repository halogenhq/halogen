import type { MessageKey, QueryBuilderProps, QueryConstraint, SelectOption } from '@halogenhq/core';
import {
    canAddRule,
    canNest,
    completeRules,
    isOr,
    newRule,
    operatorsOf,
    readGroup,
    valueKind,
    writeGroup,
    type Group,
    type OrGroups,
    type Rule,
} from '@halogenhq/core/query-builder';
import { PlusIcon, XIcon } from 'lucide-react';
import { useRef, useState } from 'react';
import { CheckboxMark, CHECKBOX_ITEM, type FilterProps } from '@/components/filters/filter-select';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useTranslator } from '@/lib/i18n';
import { fieldSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';

/** Each operator's words, and its inverse's, which a relationship's "is filled" says as "has any" and "has none". */
const OPERATORS: Record<string, MessageKey> = {
    contains: 'table.filters.query_builder.contains',
    'contains.inverse': 'table.filters.query_builder.contains_inverse',
    starts_with: 'table.filters.query_builder.starts_with',
    'starts_with.inverse': 'table.filters.query_builder.starts_with_inverse',
    ends_with: 'table.filters.query_builder.ends_with',
    'ends_with.inverse': 'table.filters.query_builder.ends_with_inverse',
    equals: 'table.filters.query_builder.equals',
    'equals.inverse': 'table.filters.query_builder.equals_inverse',
    is_min: 'table.filters.query_builder.is_min',
    'is_min.inverse': 'table.filters.query_builder.is_min_inverse',
    is_max: 'table.filters.query_builder.is_max',
    'is_max.inverse': 'table.filters.query_builder.is_max_inverse',
    is_after: 'table.filters.query_builder.is_after',
    'is_after.inverse': 'table.filters.query_builder.is_after_inverse',
    is_before: 'table.filters.query_builder.is_before',
    'is_before.inverse': 'table.filters.query_builder.is_before_inverse',
    is_date: 'table.filters.query_builder.is_date',
    'is_date.inverse': 'table.filters.query_builder.is_date_inverse',
    is_month: 'table.filters.query_builder.is_month',
    'is_month.inverse': 'table.filters.query_builder.is_month_inverse',
    is_year: 'table.filters.query_builder.is_year',
    'is_year.inverse': 'table.filters.query_builder.is_year_inverse',
    is_true: 'table.filters.query_builder.is_true',
    'is_true.inverse': 'table.filters.query_builder.is_true_inverse',
    is: 'table.filters.query_builder.is',
    'is.inverse': 'table.filters.query_builder.is_inverse',
    is_filled: 'table.filters.query_builder.is_filled',
    'is_filled.inverse': 'table.filters.query_builder.is_filled_inverse',
};

const RELATIONSHIP_OPERATORS: Record<string, MessageKey> = {
    is_filled: 'table.filters.query_builder.has',
    'is_filled.inverse': 'table.filters.query_builder.has_inverse',
};

/** The input of each kind of value that a rule types. */
const INPUT_TYPES = { text: 'text', number: 'number', date: 'date', month: 'month', year: 'number' } as const;

/**
 * The key of each rule, Or block and group that the builder shows, which an edit carries from what it replaces, so that
 * a control keeps its place and its focus as the items before it come and go.
 */
const keys = new WeakMap<object, string>();
let lastKey = 0;

function keyOf(item: object) {
    let key = keys.get(item);
    if (key === undefined) {
        key = String((lastKey += 1));
        keys.set(item, key);
    }
    return key;
}

/** `next`, under the key of `previous`, which it replaces. */
function replacing<T extends object>(previous: object, next: T): T {
    keys.set(next, keyOf(previous));
    return next;
}

type Context = {
    builder: QueryBuilderProps;
    /** The whole tree, whose rules `maxRules` counts. */
    root: Group;
};

/** The builder's props, which its filter carries beside its name and label. */
function builderOf(filter: FilterProps['filter']): QueryBuilderProps {
    return {
        constraints: Array.isArray(filter.constraints) ? (filter.constraints as QueryConstraint[]) : [],
        maxRules: typeof filter.maxRules === 'number' ? filter.maxRules : 100,
        maxDepth: typeof filter.maxDepth === 'number' ? filter.maxDepth : 5,
    };
}

/**
 * A query builder: rules on its constraints, all of which must hold, and an Or block of groups of rules of which any
 * must, nested up to its `maxDepth` and counted up to its `maxRules`. Each group adds its rules and its one Or block,
 * and each block adds and removes its groups. The filter's value holds the rules that say enough to filter, while the
 * builder keeps the others as the user writes them.
 */
export function QueryBuilderFilter({ filter, value, onChange, labelId }: FilterProps) {
    const t = useTranslator();
    const builder = builderOf(filter);
    const [group, setGroup] = useState(() => readGroup(value));
    // What the builder last sent, so that the value coming back from the list keeps the rules still being written.
    const sent = useRef(JSON.stringify(value));
    const incoming = JSON.stringify(value);
    const [seen, setSeen] = useState(incoming);
    if (incoming !== seen) {
        setSeen(incoming);
        if (incoming !== sent.current) setGroup(readGroup(value));
    }
    const update = (next: Group) => {
        setGroup(next);
        const written = writeGroup(completeRules(next, builder.constraints));
        const text = JSON.stringify(written);
        if (text === sent.current) return;
        sent.current = text;
        onChange(written);
    };

    return (
        <div role="group" aria-labelledby={labelId} className="flex flex-col gap-2">
            {group.length === 0 && (
                <p className="text-sm text-muted-foreground">{t('table.filters.query_builder.empty')}</p>
            )}
            <GroupEditor group={group} depth={1} context={{ builder, root: group }} onChange={update} />
        </div>
    );
}

type GroupProps = { group: Group; depth: number; context: Context; onChange: (group: Group) => void };

function GroupEditor({ group, depth, context, onChange }: GroupProps) {
    const t = useTranslator();
    const { builder } = context;
    const first = builder.constraints[0];
    const full = !canAddRule(builder, context.root);
    const replace = (index: number, item: Rule | OrGroups | null) =>
        onChange(
            replacing(
                group,
                item
                    ? group.map((current, at) => (at === index ? replacing(current, item) : current))
                    : group.filter((_, at) => at !== index),
            ),
        );
    const nests = canNest(builder, depth) && !group.some(isOr);

    return (
        <div className="flex flex-col gap-2">
            {group.map((item, index) =>
                isOr(item) ? (
                    <OrEditor
                        key={keyOf(item)}
                        groups={item}
                        depth={depth}
                        context={context}
                        onChange={(next) => replace(index, next)}
                    />
                ) : (
                    <RuleEditor
                        key={keyOf(item)}
                        rule={item}
                        constraints={builder.constraints}
                        onChange={(next) => replace(index, next)}
                    />
                ),
            )}
            {first && (
                <div className="flex flex-wrap items-center gap-2">
                    <Button
                        type="button"
                        variant="outline"
                        size="sm"
                        disabled={full}
                        onClick={() => onChange(replacing(group, [...group, newRule(first)]))}
                    >
                        <PlusIcon />
                        {t('table.filters.query_builder.add_rule')}
                    </Button>
                    {nests && (
                        <Button
                            type="button"
                            variant="ghost"
                            size="sm"
                            disabled={full}
                            onClick={() => onChange(replacing(group, [...group, { or: [[newRule(first)]] }]))}
                        >
                            <PlusIcon />
                            {t('table.filters.query_builder.add_or')}
                        </Button>
                    )}
                    {full && (
                        <span className="text-sm text-muted-foreground">
                            {t('table.filters.query_builder.max_rules', { count: builder.maxRules })}
                        </span>
                    )}
                </div>
            )}
        </div>
    );
}

type OrProps = { groups: OrGroups; depth: number; context: Context; onChange: (groups: OrGroups | null) => void };

/**
 * Groups of rules of which any must hold, each a group of its own one level deeper, which a new group joins with a rule
 * to fill in.
 */
function OrEditor({ groups, depth, context, onChange }: OrProps) {
    const t = useTranslator();
    const first = context.builder.constraints[0];
    const full = !canAddRule(context.builder, context.root);
    const replace = (index: number, group: Group | null) => {
        const next = group
            ? groups.or.map((current, at) => (at === index ? replacing(current, group) : current))
            : groups.or.filter((_, at) => at !== index);
        onChange(next.length ? { or: next } : null);
    };
    return (
        <div className="flex flex-col gap-2 rounded-md border border-dashed p-2">
            {groups.or.map((group, index) => (
                <div key={keyOf(group)} className="flex flex-col gap-2">
                    {index > 0 && (
                        <span className="text-xs font-medium text-muted-foreground uppercase">
                            {t('table.filters.query_builder.or')}
                        </span>
                    )}
                    <div className="flex items-start gap-2 border-s-2 ps-2">
                        <div className="min-w-0 flex-1">
                            <GroupEditor
                                group={group}
                                depth={depth + 1}
                                context={context}
                                onChange={(next) => replace(index, next)}
                            />
                        </div>
                        <Button
                            type="button"
                            variant="ghost"
                            size="icon-sm"
                            aria-label={t('table.filters.query_builder.remove_group')}
                            onClick={() => replace(index, null)}
                        >
                            <XIcon />
                        </Button>
                    </div>
                </div>
            ))}
            <div className="flex flex-wrap gap-2">
                <Button
                    type="button"
                    variant="ghost"
                    size="sm"
                    disabled={full}
                    onClick={() => onChange({ or: [...groups.or, [newRule(first)]] })}
                >
                    <PlusIcon />
                    {t('table.filters.query_builder.add_alternative')}
                </Button>
                <Button type="button" variant="ghost" size="sm" onClick={() => onChange(null)}>
                    {t('table.filters.query_builder.remove_groups')}
                </Button>
            </div>
        </div>
    );
}

type RuleProps = { rule: Rule; constraints: QueryConstraint[]; onChange: (rule: Rule | null) => void };

/** A rule: its constraint, its operator, and the value that the operator reads. */
function RuleEditor({ rule, constraints, onChange }: RuleProps) {
    const t = useTranslator();
    const constraint = constraints.find((candidate) => candidate.name === rule.constraint);
    const constraintItems = constraints.map((candidate) => ({ value: candidate.name, label: candidate.label }));
    const words = constraint?.kind === 'relationship' ? { ...OPERATORS, ...RELATIONSHIP_OPERATORS } : OPERATORS;
    const operatorItems = constraint
        ? operatorsOf(constraint).map((operator) => ({ value: operator, label: t(words[operator]) }))
        : [];
    const kind = constraint ? valueKind(constraint, rule.operator) : 'none';

    return (
        <div
            role="group"
            aria-label={constraint?.label ?? rule.constraint}
            className="flex flex-wrap items-center gap-2 rounded-md border bg-card p-2"
        >
            <Select
                items={constraintItems}
                value={rule.constraint}
                onValueChange={(name) => {
                    const next = constraints.find((candidate) => candidate.name === name);
                    if (next && name !== rule.constraint) onChange(newRule(next));
                }}
            >
                <SelectTrigger
                    aria-label={t('table.filters.query_builder.constraint')}
                    className={cn('min-w-32 flex-1 data-[size=default]:h-control', fieldSurface)}
                >
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {constraintItems.map((item) => (
                        <SelectItem key={item.value} value={item.value}>
                            {item.label}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
            <Select
                items={operatorItems}
                value={rule.operator}
                onValueChange={(operator) => {
                    if (!constraint || !operator || operator === rule.operator) return;
                    // A value of another kind doesn't carry over, as a month doesn't read as a day.
                    const same = valueKind(constraint, operator) === kind;
                    onChange(same ? { ...rule, operator } : { constraint: rule.constraint, operator });
                }}
            >
                <SelectTrigger
                    aria-label={t('table.filters.query_builder.operator')}
                    className={cn('min-w-32 flex-1 data-[size=default]:h-control', fieldSurface)}
                >
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {operatorItems.map((item) => (
                        <SelectItem key={item.value} value={item.value}>
                            {item.label}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
            {kind === 'options' ? (
                <OptionsValue
                    options={constraint?.options ?? []}
                    value={Array.isArray(rule.value) ? rule.value : []}
                    onChange={(value) => onChange({ ...rule, value })}
                />
            ) : (
                kind !== 'none' && (
                    <Input
                        type={INPUT_TYPES[kind]}
                        inputMode={kind === 'number' || kind === 'year' ? 'decimal' : undefined}
                        aria-label={t('table.filters.query_builder.value')}
                        placeholder={t('table.filters.query_builder.value')}
                        className={cn('h-control w-auto min-w-32 flex-1', fieldSurface)}
                        value={typeof rule.value === 'string' ? rule.value : ''}
                        onValueChange={(value) => onChange({ ...rule, value })}
                    />
                )
            )}
            <Button
                type="button"
                variant="ghost"
                size="icon-sm"
                className="ms-auto"
                aria-label={t('table.filters.query_builder.remove_rule')}
                onClick={() => onChange(null)}
            >
                <XIcon />
            </Button>
        </div>
    );
}

/** The options that a select constraint's rule keeps, any of which a record's value may be. */
function OptionsValue({
    options,
    value,
    onChange,
}: {
    options: SelectOption[];
    value: string[];
    onChange: (value: string[]) => void;
}) {
    const t = useTranslator();
    const labels = Object.fromEntries(options.map((option) => [option.value, option.label]));
    return (
        <Select multiple items={options} value={value} onValueChange={onChange}>
            <SelectTrigger
                aria-label={t('table.filters.query_builder.value')}
                className={cn('min-w-32 flex-1 data-[size=default]:h-control', fieldSurface)}
            >
                <SelectValue>
                    {() => (
                        <span className="truncate">
                            {value.length === 1
                                ? (labels[value[0]] ?? value[0])
                                : t('table.filters.selected', { count: value.length })}
                        </span>
                    )}
                </SelectValue>
            </SelectTrigger>
            <SelectContent>
                {options.map((option) => (
                    <SelectItem key={option.value} value={option.value} className={CHECKBOX_ITEM}>
                        <CheckboxMark />
                        {option.label}
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    );
}
