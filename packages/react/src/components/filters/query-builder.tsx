import { sameJson, type QueryBuilderProps, type QueryConstraint, type SelectOption } from '@halogenhq/core';
import { DATE_RANGES, namedRange, RANGE_LABELS } from '@halogenhq/core/date-filter';
import type { FilterOf } from '@halogenhq/core/filters';
import {
    canAddRule,
    canNest,
    completeRules,
    isOr,
    newRule,
    operatorsOf,
    operatorWords,
    readGroup,
    valueKind,
    writeGroup,
    type Group,
    type OrGroups,
    type Rule,
} from '@halogenhq/core/query-builder';
import { XIcon } from 'lucide-react';
import { useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import { CheckboxMark, CHECKBOX_ITEM, type FilterProps } from '@/components/filters/filter-select';
import { Button } from '@/components/patterns/button';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useTranslator } from '@/lib/i18n';

const INPUT_TYPES = { text: 'text', number: 'number', date: 'date', month: 'month', year: 'number' } as const;

// An edit carries the key from the item that it replaces, so that a control keeps its place and its focus as the items
// before it come and go.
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

// Takes over the key of `previous`.
function replacing<T extends object>(previous: object, next: T): T {
    keys.set(next, keyOf(previous));
    return next;
}

type Context = {
    builder: QueryBuilderProps;
    // `maxRules` counts the rules of the whole tree.
    root: Group;
};

// The filter's value holds the rules that say enough to filter, while the builder keeps the others as the user writes
// them.
export function QueryBuilderFilter({
    filter: builder,
    value,
    onChange,
    labelId,
}: FilterProps<FilterOf<'QueryBuilder'>>) {
    const t = useTranslator();
    const [group, setGroup] = useState(() => readGroup(value));
    // What the builder last sent, so that the value coming back from the list keeps the rules still being written.
    const [sent, setSent] = useState(value);
    const [seen, setSeen] = useState(value);
    if (!sameJson(value, seen)) {
        setSeen(value);
        if (!sameJson(value, sent)) {
            setSent(value);
            setGroup(readGroup(value));
        }
    }
    const update = (next: Group) => {
        setGroup(next);
        const written = writeGroup(completeRules(next, builder.constraints));
        if (sameJson(written, sent)) return;
        setSent(written);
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

// Renders the change, then moves the focus to the field of the item at `index`, or to `fallback` past the last one.
function changeAndFocus(change: () => void, list: HTMLElement | null, index: number, fallback?: HTMLElement | null) {
    flushSync(change);
    const items = list?.querySelectorAll(':scope > [data-query-item]') ?? [];
    const field = items[index]?.querySelector<HTMLElement>('[role=combobox]');
    (field ?? fallback)?.focus();
}

type GroupProps = {
    group: Group;
    depth: number;
    context: Context;
    onChange: (group: Group) => void;
};

function GroupEditor({ group, depth, context, onChange }: GroupProps) {
    const t = useTranslator();
    const { builder } = context;
    const first = builder.constraints[0];
    const full = !canAddRule(builder, context.root);
    const list = useRef<HTMLDivElement>(null);
    const addRule = useRef<HTMLButtonElement>(null);
    const change = (next: Group) => onChange(replacing(group, next));
    const add = (item: Rule | OrGroups) => changeAndFocus(() => change([...group, item]), list.current, group.length);
    const replace = (index: number, item: Rule | OrGroups | null) => {
        if (item) return change(group.map((current, at) => (at === index ? replacing(current, item) : current)));
        const rest = group.filter((_, at) => at !== index);
        changeAndFocus(() => change(rest), list.current, index, addRule.current);
    };
    const nests = canNest(builder, depth) && !group.some(isOr);

    return (
        <div ref={list} className="flex flex-col gap-2">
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
                        ref={addRule}
                        type="button"
                        variant="outline"
                        size="sm"
                        disabled={full}
                        onClick={() => add(newRule(first))}
                    >
                        {t('table.filters.query_builder.add_rule')}
                    </Button>
                    {nests && (
                        <Button
                            type="button"
                            variant="ghost"
                            size="sm"
                            disabled={full}
                            onClick={() => add({ or: [[newRule(first)]] })}
                        >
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

type OrProps = {
    groups: OrGroups;
    depth: number;
    context: Context;
    onChange: (groups: OrGroups | null) => void;
};

// Any of the groups must hold, each one level deeper. A new one starts with a rule to fill in.
function OrEditor({ groups, depth, context, onChange }: OrProps) {
    const t = useTranslator();
    const first = context.builder.constraints[0];
    const full = !canAddRule(context.builder, context.root);
    const list = useRef<HTMLDivElement>(null);
    const addAlternative = useRef<HTMLButtonElement>(null);
    const replace = (index: number, group: Group) =>
        onChange({ or: groups.or.map((current, at) => (at === index ? replacing(current, group) : current)) });
    const remove = (index: number) => {
        const rest = groups.or.filter((_, at) => at !== index);
        if (rest.length === 0) return onChange(null);
        changeAndFocus(() => onChange({ or: rest }), list.current, index, addAlternative.current);
    };
    const add = () =>
        changeAndFocus(() => onChange({ or: [...groups.or, [newRule(first)]] }), list.current, groups.or.length);
    return (
        <div ref={list} data-query-item="" className="flex flex-col gap-2 rounded-md border p-2">
            {groups.or.map((group, index) => (
                <div key={keyOf(group)} data-query-item="" className="flex flex-col gap-2">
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
                            onClick={() => remove(index)}
                        >
                            <XIcon />
                        </Button>
                    </div>
                </div>
            ))}
            <div className="flex flex-wrap gap-2">
                <Button ref={addAlternative} type="button" variant="ghost" size="sm" disabled={full} onClick={add}>
                    {t('table.filters.query_builder.add_alternative')}
                </Button>
                <Button type="button" variant="ghost" size="sm" onClick={() => onChange(null)}>
                    {t('table.filters.query_builder.remove_groups')}
                </Button>
            </div>
        </div>
    );
}

type RuleProps = {
    rule: Rule;
    constraints: QueryConstraint[];
    onChange: (rule: Rule | null) => void;
};

function RuleEditor({ rule, constraints, onChange }: RuleProps) {
    const t = useTranslator();
    const constraint = constraints.find((candidate) => candidate.name === rule.constraint);
    const constraintItems = constraints.map((candidate) => ({ value: candidate.name, label: candidate.label }));
    const words = constraint ? operatorWords(constraint) : {};
    const operatorItems = constraint
        ? operatorsOf(constraint).map((operator) => ({ value: operator, label: t(words[operator]) }))
        : [];
    const kind = constraint ? valueKind(constraint, rule.operator) : 'none';

    return (
        <div
            role="group"
            data-query-item=""
            aria-label={constraint?.label ?? rule.constraint}
            className="flex flex-wrap items-center gap-2 rounded-md border bg-card p-2"
        >
            <WordSelect
                label={t('table.filters.query_builder.constraint')}
                items={constraintItems}
                value={rule.constraint}
                onChange={(name) => {
                    const next = constraints.find((candidate) => candidate.name === name);
                    if (next && name !== rule.constraint) onChange(newRule(next));
                }}
            />
            <WordSelect
                label={t('table.filters.query_builder.operator')}
                items={operatorItems}
                value={rule.operator}
                onChange={(operator) => {
                    if (!constraint || operator === rule.operator) return;
                    // A value of another kind doesn't carry over, as a month doesn't read as a day.
                    const same = valueKind(constraint, operator) === kind;
                    onChange(same ? { ...rule, operator } : { constraint: rule.constraint, operator });
                }}
            />
            {kind === 'options' && (
                <OptionsValue
                    options={constraint?.options ?? []}
                    value={Array.isArray(rule.value) ? rule.value : []}
                    onChange={(value) => onChange({ ...rule, value })}
                />
            )}
            {kind === 'range' && (
                <WordSelect
                    label={t('table.filters.query_builder.value')}
                    items={DATE_RANGES.map((range) => ({ value: range, label: t(RANGE_LABELS[range]) }))}
                    value={namedRange(rule.value)}
                    onChange={(value) => onChange({ ...rule, value })}
                />
            )}
            {kind in INPUT_TYPES && (
                <Input
                    type={INPUT_TYPES[kind as keyof typeof INPUT_TYPES]}
                    inputMode={kind === 'number' || kind === 'year' ? 'decimal' : undefined}
                    aria-label={t('table.filters.query_builder.value')}
                    placeholder={t('table.filters.query_builder.value')}
                    className="h-8 w-auto min-w-32 flex-1"
                    value={typeof rule.value === 'string' ? rule.value : ''}
                    onValueChange={(value) => onChange({ ...rule, value })}
                />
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

function WordSelect({
    label,
    items,
    value,
    onChange,
}: {
    label: string;
    items: { value: string; label: string }[];
    value: string | null;
    onChange: (value: string) => void;
}) {
    return (
        <Select items={items} value={value} onValueChange={(next) => next && onChange(next)}>
            <SelectTrigger aria-label={label} className="min-w-32 flex-1">
                <SelectValue placeholder={label} />
            </SelectTrigger>
            <SelectContent>
                <SelectGroup>
                    {items.map((item) => (
                        <SelectItem key={item.value} value={item.value}>
                            {item.label}
                        </SelectItem>
                    ))}
                </SelectGroup>
            </SelectContent>
        </Select>
    );
}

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
            <SelectTrigger aria-label={t('table.filters.query_builder.value')} className="min-w-32 flex-1">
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
                <SelectGroup>
                    {options.map((option) => (
                        <SelectItem key={option.value} value={option.value} className={CHECKBOX_ITEM}>
                            <CheckboxMark />
                            {option.label}
                        </SelectItem>
                    ))}
                </SelectGroup>
            </SelectContent>
        </Select>
    );
}
