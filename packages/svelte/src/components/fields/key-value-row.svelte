<script lang="ts">
    import type { KeyValue } from '@halogenhq/core';
    import Trash2Icon from '@lucide/svelte/icons/trash-2';
    import { MovesMenu, SortableMoves } from '@/components/fields/moves-menu';
    import { SortableButtons, SortableHandle } from '@/components/fields/sortable';
    import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
    import { FieldError } from '@/components/ui/field';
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
        valueLocked,
        fault,
        faultId,
        deletable,
        buttons,
        handle,
        ariaDescribedBy,
        invalid,
        disabled,
        onEdit,
        onBlur,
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
        valueLocked: boolean;
        // Why the row isn't saved as it is typed.
        fault?: 'repeated' | 'missing' | null;
        faultId: string;
        deletable: boolean;
        // Whether arrows move the row too.
        buttons: boolean;
        handle?: { value: string; instructions: string };
        ariaDescribedBy?: string;
        invalid: boolean;
        disabled: boolean;
        onEdit: (part: 'key' | 'value', text: string) => void;
        onBlur?: () => void;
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
    aria-invalid={invalid || !!fault}
    aria-describedby={[ariaDescribedBy, fault && faultId].filter(Boolean).join(' ') || undefined}
    onblur={onBlur}
/>
<Input
    bind:value={() => row.value, (text) => onEdit('value', text ?? '')}
    placeholder={component.valuePlaceholder ?? undefined}
    {disabled}
    readonly={valueLocked || undefined}
    aria-label={`${valueLabel} ${index + 1}`}
    aria-invalid={invalid}
    aria-describedby={ariaDescribedBy}
    onblur={onBlur}
/>
<!-- A row that has no room for the buttons folds them into a menu. -->
{#if handle && buttons}
    <div class="@md:hidden">
        <MovesMenu title={name}>
            <SortableMoves value={handle.value} />
            {#if deletable}
                <DropdownMenuItem onclick={onRemove}>{t('forms.fields.key_value.remove')}</DropdownMenuItem>
            {/if}
        </MovesMenu>
    </div>
{/if}
<div class={cn('flex items-center gap-1', buttons && '@max-md:hidden')}>
    {#if handle && buttons}<SortableButtons value={handle.value} label={name} />{/if}
    {#if deletable}
        <ItemButton label={`${t('forms.fields.key_value.remove')} ${index + 1}`} size="icon" onclick={onRemove}>
            <Trash2Icon aria-hidden="true" />
        </ItemButton>
    {/if}
</div>
{#if fault}
    <FieldError id={faultId} class={handle ? 'col-start-2 -col-end-1' : 'col-span-full'}>
        {t(`forms.fields.key_value.${fault}`)}
    </FieldError>
{/if}
