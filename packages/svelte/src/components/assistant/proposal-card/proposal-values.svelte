<script lang="ts">
    import type { ActivityChange, Component, Proposal } from '@halogenhq/core';
    import { changeOptionLabel, changeParts, type ChangeParts, valueText } from '@halogenhq/core/activity';
    import Pairs from '@/components/assistant/pairs.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { useLocale } from '@/lib/panel-context.svelte';

    // Each field from its old value to the proposed one, then what an action runs with. A secret field shows the value that
    // the approval writes, which the model wrote, and keeps the one before hidden.
    let { proposal }: { proposal: Proposal } = $props();
    const t = useTranslator();
    const locale = useLocale();

    function text(value: unknown, field?: Component): string {
        if (value === null || value === undefined || value === '') return t('values.empty');
        return valueText(field, value, locale.current) ?? (typeof value === 'string' ? value : JSON.stringify(value));
    }
    function valueOf(change: ActivityChange): string | ChangeParts {
        if (change.masked) return t('assistant.proposal.masked', { new: text(change.new, change.component) });
        const [old, current] = [change.old, change.new].map((value) =>
            text(changeOptionLabel(change, value) ?? value, change.component),
        );
        return changeParts(change, locale.current) ?? t('assistant.proposal.change', { old, new: current });
    }
    const pairs = $derived([
        ...(proposal.changes ?? []).map((change) => ({
            name: `change-${change.field}`,
            label: change.label,
            value: valueOf(change),
        })),
        ...(proposal.input ?? []).map(({ field, label, value, component }) => ({
            name: `input-${field}`,
            label,
            value: text(value, component),
        })),
    ]);
</script>

{#if pairs.length > 0}
    <Pairs {pairs} />
{/if}
