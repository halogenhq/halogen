<script lang="ts">
    import { isPresented, type ActivityChange, type FieldComponent } from '@halogenhq/core';
    import { changeOptionLabel, heldItems } from '@halogenhq/core/activity';
    import FieldValue from '@/components/entries/field-value.svelte';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import ItemList from './item-list.svelte';

    // A value of a change, as the record's View page formats its field.
    let { change, value }: { change: ActivityChange; value: unknown } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const field = $derived(change.component as FieldComponent | undefined);
    const empty = $derived(value === null || value === undefined || value === '');
    const items = $derived(empty ? undefined : heldItems(change, value, t, locale.current));
    const title = $derived(changeOptionLabel(change, value));
    const text = $derived(title ?? value);
</script>

{#if empty}
    <span class="text-muted-foreground italic">{t('activity.empty_value')}</span>
{:else if items}
    <ItemList {items} held />
{:else if field && isPresented(field)}
    <FieldValue component={{ ...field, hiddenLabel: true }} {value} optionLabel={title} />
{:else}
    <span class="wrap-anywhere">{typeof text === 'string' ? text : JSON.stringify(text)}</span>
{/if}
