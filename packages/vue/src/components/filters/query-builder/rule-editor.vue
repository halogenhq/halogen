<script setup lang="ts">
import type { QueryConstraint } from '@halogenhq/core';
import { DATE_RANGES, namedRange, RANGE_LABELS } from '@halogenhq/core/date-filter';
import { newRule, operatorWords, operatorsOf, valueKind, type Rule } from '@halogenhq/core/query-builder';
import { XIcon } from '@lucide/vue';
import { computed } from 'vue';
import OptionsValue from './options-value.vue';
import WordSelect from './word-select.vue';
import { Button } from '@/components/patterns/button';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';

const { rule, constraints } = defineProps<{ rule: Rule; constraints: QueryConstraint[] }>();
const emit = defineEmits<{ change: [rule: Rule | null] }>();

const INPUT_TYPES = { text: 'text', number: 'number', date: 'date', month: 'month', year: 'number' } as const;

const t = useTranslator();
const constraint = computed(() => constraints.find((candidate) => candidate.name === rule.constraint));
const constraintItems = computed(() => constraints.map(({ name, label }) => ({ value: name, label })));
const operatorItems = computed(() => {
    if (!constraint.value) return [];
    const words = operatorWords(constraint.value);
    return operatorsOf(constraint.value).map((operator) => ({ value: operator, label: t(words[operator]) }));
});
const rangeItems = computed(() => DATE_RANGES.map((range) => ({ value: range, label: t(RANGE_LABELS[range]) })));
const kind = computed(() => (constraint.value ? valueKind(constraint.value, rule.operator) : 'none'));

function changeConstraint(name: string | null) {
    const next = constraints.find((candidate) => candidate.name === name);
    if (next && name !== rule.constraint) emit('change', newRule(next));
}

function changeOperator(operator: string | null) {
    if (!constraint.value || !operator || operator === rule.operator) return;
    // A value of another kind doesn't carry over, as a month doesn't read as a day.
    const same = valueKind(constraint.value, operator) === kind.value;
    emit('change', same ? { ...rule, operator } : { constraint: rule.constraint, operator });
}

const changeValue = (value: string | string[]) => emit('change', { ...rule, value });
</script>

<template>
    <div
        role="group"
        data-query-item=""
        :aria-label="constraint?.label ?? rule.constraint"
        class="flex flex-wrap items-center gap-2 rounded-md border bg-card p-2"
    >
        <WordSelect
            :label="t('table.filters.query_builder.constraint')"
            :items="constraintItems"
            :value="rule.constraint"
            @change="changeConstraint"
        />
        <WordSelect
            :label="t('table.filters.query_builder.operator')"
            :items="operatorItems"
            :value="rule.operator"
            @change="changeOperator"
        />
        <OptionsValue
            v-if="kind === 'options'"
            :options="constraint?.options ?? []"
            :value="Array.isArray(rule.value) ? rule.value : []"
            @change="changeValue"
        />
        <WordSelect
            v-else-if="kind === 'range'"
            :label="t('table.filters.query_builder.value')"
            :items="rangeItems"
            :value="namedRange(rule.value)"
            @change="(range) => range && changeValue(range)"
        />
        <Input
            v-else-if="kind !== 'none'"
            :type="INPUT_TYPES[kind]"
            :inputmode="kind === 'number' || kind === 'year' ? 'decimal' : undefined"
            :aria-label="t('table.filters.query_builder.value')"
            :placeholder="t('table.filters.query_builder.value')"
            class="h-8 w-auto min-w-32 flex-1"
            :value="typeof rule.value === 'string' ? rule.value : ''"
            @value-change="changeValue"
        />
        <Button
            type="button"
            variant="ghost"
            size="icon-sm"
            class="ms-auto"
            :aria-label="t('table.filters.query_builder.remove_rule')"
            @click="$emit('change', null)"
        >
            <XIcon />
        </Button>
    </div>
</template>
