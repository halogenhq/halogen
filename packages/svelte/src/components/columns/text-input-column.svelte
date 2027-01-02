<script lang="ts">
    import { colorClass, isBlankText, type Color, type ResourceRecord, type TextInputColumn } from '@halogenhq/core';
    import { numberInputText, readNumber, steppedText } from '@halogenhq/core/number-input';
    import { focusCellBeside, type CellWrite } from '@halogenhq/core/table';
    import { isComposing } from '@ui-sdk/core';
    import { CellControl, useCellWrite } from '@/components/columns/cell-write';
    import Icon from '@/components/icon.svelte';
    import { InputGroup, InputGroupAddon, InputGroupInput, InputGroupText } from '@/components/ui/input-group';
    import { useFormattingLocale } from '@/lib/format';
    import { useNavigation } from '@/lib/use-row-navigation.svelte';

    // A number input reads what is typed in the page's formatting locale and steps with the arrows, as a form's does.
    // Enter goes to the same column of the next row, and with Shift of the one before it. The input saves as it is left.
    let {
        column,
        value,
        write,
    }: { column: TextInputColumn; value: unknown; record: ResourceRecord; write?: CellWrite | null } = $props();
    const cell = useCellWrite(() => write);
    useNavigation('cells', () => !cell.disabled);

    const locale = useFormattingLocale();
    const isNumber = $derived(column.type === 'number');
    const shown = $derived(
        isNumber ? numberInputText(value, locale.current) : value === null || value === undefined ? '' : String(value),
    );
    // A save that lands, or a rollback, restarts the draft.
    let draft = $derived(shown);
    const number = $derived(isNumber ? readNumber(draft, locale.current) : null);

    function commit() {
        if (draft === shown) return;
        const blank = isBlankText(draft);
        if (blank && column.nullable === true) return cell.save(null);
        cell.save(isNumber && !blank ? number : draft);
    }

    function onkeydown(event: KeyboardEvent) {
        if (isComposing(event)) return;
        if (event.key === 'Enter' && !focusCellBeside(event.target as HTMLElement, event.shiftKey ? -1 : 1)) commit();
        if (event.key === 'Escape') draft = shown;
        const stepped = isNumber ? steppedText(draft, event, locale.current, column.step ?? 1) : null;
        if (stepped === null) return;
        event.preventDefault();
        draft = stepped;
    }

    const iconClass = (color: Color | null | undefined) => (color ? colorClass(color, 'solidText') : undefined);
</script>

<CellControl error={cell.error} fills>
    <InputGroup aria-disabled={cell.disabled || undefined} class="h-7 min-w-32">
        <InputGroupInput
            bind:value={() => draft, (text) => (draft = String(text ?? ''))}
            type={isNumber ? 'text' : (column.type ?? 'text')}
            role={isNumber ? 'spinbutton' : undefined}
            inputmode={column.inputMode ?? (isNumber ? 'decimal' : undefined)}
            aria-valuenow={typeof number === 'number' ? number : undefined}
            placeholder={column.placeholder ?? undefined}
            disabled={cell.disabled}
            aria-label={column.label}
            aria-invalid={!!cell.error}
            onblur={commit}
            {onkeydown}
        />
        {#if column.prefix || column.prefixIcon}
            <InputGroupAddon align="inline-start">
                {#if column.prefix}
                    <InputGroupText><bdi>{column.prefix}</bdi></InputGroupText>
                {/if}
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
                {#if column.suffix}
                    <InputGroupText><bdi>{column.suffix}</bdi></InputGroupText>
                {/if}
            </InputGroupAddon>
        {/if}
    </InputGroup>
</CellControl>
