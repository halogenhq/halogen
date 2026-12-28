<script lang="ts">
    import {
        colorClass,
        isBlankText,
        isComposing,
        type Color,
        type ResourceRecord,
        type TextInputColumn,
    } from '@halogenhq/core';
    import { readNumber } from '@halogenhq/core/number-input';
    import type { CellWrite } from '@halogenhq/core/table';
    import { CellControl, useCellWrite } from '@/components/columns/cell-write';
    import Icon from '@/components/icon.svelte';
    import { InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@/components/ui/input-group';

    let {
        column,
        value,
        write,
    }: { column: TextInputColumn; value: unknown; record: ResourceRecord; write?: CellWrite | null } = $props();
    const cell = useCellWrite(() => write);

    const shown = $derived(value === null || value === undefined ? '' : String(value));
    // A save that lands, or a rollback, restarts the draft.
    let draft = $derived(shown);
    const isNumber = $derived(column.type === 'number');

    function commit() {
        if (draft === shown) return;
        const blank = isBlankText(draft);
        if (blank && column.nullable === true) return cell.save(null);
        cell.save(isNumber && !blank ? readNumber(draft) : draft);
    }

    function onkeydown(event: KeyboardEvent) {
        if (isComposing(event)) return;
        if (event.key === 'Enter') commit();
        if (event.key === 'Escape') draft = shown;
    }

    const iconClass = (color: Color | null | undefined) => (color ? colorClass(color, 'solidText') : undefined);
</script>

<CellControl error={cell.error} fills>
    <InputGroup aria-disabled={cell.disabled || undefined} class="h-7 min-w-32">
        <InputGroupInput
            bind:value={() => draft, (text) => (draft = String(text ?? ''))}
            type={column.type ?? 'text'}
            inputmode={column.inputMode ?? undefined}
            step={isNumber ? (column.step ?? 'any') : undefined}
            placeholder={column.placeholder ?? undefined}
            disabled={cell.disabled}
            aria-label={column.label}
            aria-invalid={!!cell.error}
            onblur={commit}
            {onkeydown}
        />
        {#if column.prefix || column.prefixIcon}
            <InputGroupAddon align="inline-start">
                {#if column.prefix}<InputGroupText><bdi>{column.prefix}</bdi></InputGroupText>{/if}
                {#if column.prefixIcon}
                    <Icon name={column.prefixIcon} aria-hidden="true" class={iconClass(column.prefixIconColor)} />
                {/if}
            </InputGroupAddon>
        {/if}
        {#if column.suffix || column.suffixIcon}
            <InputGroupAddon align="inline-end">
                {#if column.suffixIcon}
                    <Icon name={column.suffixIcon} aria-hidden="true" class={iconClass(column.suffixIconColor)} />
                {/if}
                {#if column.suffix}<InputGroupText><bdi>{column.suffix}</bdi></InputGroupText>{/if}
            </InputGroupAddon>
        {/if}
    </InputGroup>
</CellControl>
