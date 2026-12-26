<script setup lang="ts">
import type { ActivityChange, Proposal } from '@halogenhq/core';
import { changeOptionLabel, changeParts, type ChangeParts } from '@halogenhq/core/activity';
import { computed } from 'vue';
import Pairs from '@/components/assistant/pairs.vue';
import { useTranslator } from '@/lib/i18n';

// Each field from its old value to the proposed one, then what an action runs with. A secret field shows the value that
// the approval writes, which the model wrote, and keeps the one before hidden.
const { proposal } = defineProps<{ proposal: Proposal }>();
const t = useTranslator();

function text(value: unknown): string {
    if (value === null || value === undefined || value === '') return t('values.empty');
    return typeof value === 'string' ? value : JSON.stringify(value);
}
function valueOf(change: ActivityChange): string | ChangeParts {
    if (change.masked) return t('assistant.proposal.masked', { new: text(change.new) });
    const [old, current] = [change.old, change.new].map((value) => text(changeOptionLabel(change, value) ?? value));
    return changeParts(change, t) ?? t('assistant.proposal.change', { old, new: current });
}
const pairs = computed(() => [
    ...(proposal.changes ?? []).map((change) => ({
        name: `change-${change.field}`,
        label: change.label,
        value: valueOf(change),
    })),
    ...(proposal.input ?? []).map(({ field, label, value }) => ({
        name: `input-${field}`,
        label,
        value: text(value),
    })),
]);
</script>

<template>
    <Pairs v-if="pairs.length > 0" :pairs="pairs" />
</template>
