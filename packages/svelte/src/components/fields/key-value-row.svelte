<script lang="ts">
    import type { KeyValue } from '@halogenhq/core';
    import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
    import ArrowUpIcon from '@lucide/svelte/icons/arrow-up';
    import Trash2Icon from '@lucide/svelte/icons/trash-2';
    import { SortableHandle } from '@/components/fields/sortable';
    import { Input } from '@/components/ui/input';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import ItemButton from './item-button.svelte';

    let {
        row,
        index,
        name,
        keyLabel,
        valueLabel,
        component,
        id,
        keyLocked,
        deletable,
        buttons,
        isLast,
        handle,
        ariaDescribedBy,
        invalid,
        disabled,
        onEdit,
        onBlur,
        onMove,
        onRemove,
    }: {
        row: { key: string; value: string };
        index: number;
        // What its buttons call it.
        name: string;
        keyLabel: string;
        valueLabel: string;
        component: KeyValue;
        // The field's, which its first row's key takes.
        id?: string;
        keyLocked: boolean;
        deletable: boolean;
        // Whether arrows move the row too.
        buttons: boolean;
        isLast: boolean;
        handle?: { value: string; instructions: string };
        ariaDescribedBy?: string;
        invalid: boolean;
        disabled: boolean;
        onEdit: (part: 'key' | 'value', text: string) => void;
        onBlur?: () => void;
        onMove: (by: number) => void;
        onRemove: () => void;
    } = $props();
    const t = useTranslator();
</script>

{#if handle}<SortableHandle value={handle.value} label={name} instructions={handle.instructions} />{/if}
<Input
    {id}
    bind:value={() => row.key, (text) => onEdit('key', text ?? '')}
    placeholder={component.keyPlaceholder ?? undefined}
    {disabled}
    readonly={keyLocked || undefined}
    aria-label={`${keyLabel} ${index + 1}`}
    aria-invalid={invalid}
    aria-describedby={ariaDescribedBy}
    onblur={onBlur}
/>
<Input
    bind:value={() => row.value, (text) => onEdit('value', text ?? '')}
    placeholder={component.valuePlaceholder ?? undefined}
    {disabled}
    readonly={!!component.readOnly || !!component.withoutEditingValues || undefined}
    aria-label={`${valueLabel} ${index + 1}`}
    aria-invalid={invalid}
    aria-describedby={ariaDescribedBy}
    onblur={onBlur}
/>
<div
    class={cn('flex items-center gap-1', buttons && '@max-md:col-[2/-1] @max-md:row-start-2 @max-md:justify-self-end')}
>
    {#if buttons}
        <ItemButton
            label={t('forms.fields.key_value.move_up', { label: name })}
            disabled={index === 0}
            onclick={() => onMove(-1)}
        >
            <ArrowUpIcon aria-hidden="true" />
        </ItemButton>
        <ItemButton
            label={t('forms.fields.key_value.move_down', { label: name })}
            disabled={isLast}
            onclick={() => onMove(1)}
        >
            <ArrowDownIcon aria-hidden="true" />
        </ItemButton>
    {/if}
    {#if deletable}
        <ItemButton label={`${t('forms.fields.key_value.remove')} ${index + 1}`} size="icon" onclick={onRemove}>
            <Trash2Icon aria-hidden="true" />
        </ItemButton>
    {/if}
</div>
