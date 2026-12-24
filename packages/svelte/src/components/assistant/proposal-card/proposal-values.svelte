<script lang="ts">
    import type { Proposal } from '@halogenhq/core';
    import Pairs from '@/components/assistant/pairs.svelte';
    import { useTranslator } from '@/lib/i18n';

    // Each field from its old value to the proposed one, then what an action runs with. A secret field shows the value that
    // the approval writes, which the model wrote, and keeps the one before hidden.
    let { proposal }: { proposal: Proposal } = $props();
    const t = useTranslator();

    function text(value: unknown): string {
        if (value === null || value === undefined || value === '') return t('values.empty');
        return typeof value === 'string' ? value : JSON.stringify(value);
    }
    const pairs = $derived([
        ...(proposal.changes ?? []).map((change) => ({
            name: `change-${change.field}`,
            label: change.label,
            value: change.masked
                ? t('assistant.proposal.masked', { new: text(change.new) })
                : t('assistant.proposal.change', { old: text(change.old), new: text(change.new) }),
        })),
        ...(proposal.input ?? []).map(({ field, label, value }) => ({
            name: `input-${field}`,
            label,
            value: text(value),
        })),
    ]);
</script>

{#if pairs.length > 0}
    <Pairs {pairs} />
{/if}
