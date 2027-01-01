<script lang="ts">
    import { listData, isLocked } from '@halogenhq/core/choices';
    import { SelectClear } from '@ui-sdk/svelte/select';
    import {
        ChosenValue,
        ClearButton,
        SelectOptions,
        Trigger,
        type SingleProps,
    } from '@/components/fields/select-parts';
    import { Select, SelectContent } from '@/components/ui/select';

    // A nullable column's select clears with the button between its value and its chevron, which UI SDK keeps beside the
    // trigger, since a button can't hold another. Like the plain multiple select, it keeps the focus on its trigger
    // while its list is open, as WAI-ARIA's select-only combobox does, with `virtualFocus`.
    let { choice, value, onChange, onBlur }: SingleProps = $props();
    const isDisabled = (key: string) => choice.disabledOptions.includes(key);
    const clears = $derived(choice.clearable && !isLocked(choice));
</script>

<Select
    virtualFocus
    name={choice.name}
    items={listData(choice, isDisabled)}
    itemToLabel={choice.label}
    placeholder={choice.placeholder}
    required={choice.required}
    disabled={choice.disabled}
    readOnly={choice.readOnly}
    bind:value={() => value, (key) => onChange(key ?? null)}
>
    <div data-slot="select" class="relative @md:max-w-96">
        <Trigger {choice} clears={clears && value !== null} {onBlur}><ChosenValue {choice} /></Trigger>
        {#if clears}
            <SelectClear>
                {#snippet render({ props })}<ClearButton {...props} />{/snippet}
            </SelectClear>
        {/if}
    </div>
    <SelectContent side={choice.side} alignItemWithTrigger={choice.side === undefined}>
        <SelectOptions {choice} {isDisabled} />
    </SelectContent>
</Select>
