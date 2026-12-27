<script module lang="ts">
    const INPUT_TYPES = { text: 'text', number: 'number', date: 'date', month: 'month', year: 'number' } as const;
</script>

<script lang="ts">
    import type { QueryConstraint } from '@halogenhq/core';
    import { DATE_RANGES, namedRange, RANGE_LABELS } from '@halogenhq/core/date-filter';
    import { newRule, operatorWords, operatorsOf, valueKind, type Rule } from '@halogenhq/core/query-builder';
    import XIcon from '@lucide/svelte/icons/x';
    import { Button } from '@/components/patterns/button';
    import { Input } from '@/components/ui/input';
    import { useTranslator } from '@/lib/i18n';
    import OptionsValue from './options-value.svelte';
    import WordSelect from './word-select.svelte';

    let {
        rule,
        constraints,
        onChange,
    }: { rule: Rule; constraints: QueryConstraint[]; onChange: (rule: Rule | null) => void } = $props();

    const t = useTranslator();
    const constraint = $derived(constraints.find((candidate) => candidate.name === rule.constraint));
    const constraintItems = $derived(constraints.map(({ name, label }) => ({ value: name, label })));
    const operatorItems = $derived.by(() => {
        if (!constraint) return [];
        const words = operatorWords(constraint);
        return operatorsOf(constraint).map((operator) => ({ value: operator, label: t(words[operator]) }));
    });
    const kind = $derived(constraint ? valueKind(constraint, rule.operator) : 'none');

    function changeConstraint(name: string | null) {
        const next = constraints.find((candidate) => candidate.name === name);
        if (next && name !== rule.constraint) onChange(newRule(next));
    }

    function changeOperator(operator: string | null) {
        if (!constraint || !operator || operator === rule.operator) return;
        // A value of another kind doesn't carry over, as a month doesn't read as a day.
        const same = valueKind(constraint, operator) === kind;
        onChange(same ? { ...rule, operator } : { constraint: rule.constraint, operator });
    }

    const changeValue = (value: string | string[]) => onChange({ ...rule, value });
</script>

<div
    class="flex flex-wrap items-center gap-2 rounded-md border bg-card p-2"
    role="group"
    data-query-item=""
    aria-label={constraint?.label ?? rule.constraint}
>
    <WordSelect
        label={t('table.filters.query_builder.constraint')}
        items={constraintItems}
        value={rule.constraint}
        onChange={changeConstraint}
    />
    <WordSelect
        label={t('table.filters.query_builder.operator')}
        items={operatorItems}
        value={rule.operator}
        onChange={changeOperator}
    />
    {#if kind === 'options'}
        <OptionsValue
            options={constraint?.options ?? []}
            value={Array.isArray(rule.value) ? rule.value : []}
            onChange={changeValue}
        />
    {:else if kind === 'range'}
        <WordSelect
            label={t('table.filters.query_builder.value')}
            items={DATE_RANGES.map((range) => ({ value: range, label: t(RANGE_LABELS[range]) }))}
            value={namedRange(rule.value)}
            onChange={(range) => range && changeValue(range)}
        />
    {:else if kind !== 'none'}
        <Input
            class="h-8 w-auto min-w-32 flex-1"
            type={INPUT_TYPES[kind]}
            inputmode={kind === 'number' || kind === 'year' ? 'decimal' : undefined}
            aria-label={t('table.filters.query_builder.value')}
            placeholder={t('table.filters.query_builder.value')}
            value={typeof rule.value === 'string' ? rule.value : ''}
            onValueChange={changeValue}
        />
    {/if}
    <Button
        class="ms-auto"
        type="button"
        variant="ghost"
        size="icon-sm"
        aria-label={t('table.filters.query_builder.remove_rule')}
        onclick={() => onChange(null)}
    >
        <XIcon />
    </Button>
</div>
