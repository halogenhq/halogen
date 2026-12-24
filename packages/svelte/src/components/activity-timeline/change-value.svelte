<script lang="ts">
    import { isPresented, type ActivityChange, type FieldComponent } from '@halogenhq/core';
    import FieldValue from '@/components/entries/field-value.svelte';
    import { useTranslator } from '@/lib/i18n';

    // A value of a change, as the record's View page formats its field.
    let { change, value }: { change: ActivityChange; value: unknown } = $props();
    const t = useTranslator();
    const field = $derived(change.component as FieldComponent | undefined);
</script>

{#if value === null || value === undefined || value === ''}
    <span class="text-muted-foreground italic">{t('activity.empty_value')}</span>
{:else if field && isPresented(field)}
    <FieldValue component={{ ...field, hiddenLabel: true }} {value} />
{:else}
    <span class="wrap-anywhere">{typeof value === 'string' ? value : JSON.stringify(value)}</span>
{/if}
