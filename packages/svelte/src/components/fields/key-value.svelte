<script module lang="ts">
    import { keyValueOf, keyValuePairs } from '@halogenhq/core';
    import type { FormDataConvertible } from '@inertiajs/core';

    // `stored` marks a pair that the value held, whose key `withoutEditingKeys` keeps. Its own `id` keeps the row's
    // inputs and their focus as the rows before it go or move.
    type Row = { id: number; key: string; value: string; stored?: boolean };

    let lastRow = 0;

    function toRows(value: FormDataConvertible): Row[] {
        return keyValuePairs(value).map(([key, text]) => ({ id: (lastRow += 1), key, value: text, stored: true }));
    }

    const LINE = 'col-span-full grid grid-cols-subgrid items-center';
    const HEADING = 'col-span-full grid grid-cols-subgrid text-sm text-muted-foreground';
</script>

<script lang="ts">
    import {
        errorId,
        holdsNested,
        isBlankText,
        keyFaults,
        sameJson,
        type FieldProps,
        type KeyValue,
    } from '@halogenhq/core';
    import PlusIcon from '@lucide/svelte/icons/plus';
    import { untrack } from 'svelte';
    import { SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
    import { Button } from '@/components/patterns/button';
    import { useTranslator } from '@/lib/i18n';
    import { useItemFocus } from '@/lib/use-item-focus.svelte';
    import { useOfferBack } from '@/lib/use-offer-back.svelte';
    import KeyValueRow from './key-value-row.svelte';

    // The value holds the rows that have a key, a key once with its last row's value, as an object, or as a list in the
    // rows' order where the field is `reorderable`. A row being typed keeps its place while its key is empty or repeats
    // another, which it says. Pairs that hold a list or an object can't change.
    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<KeyValue> = $props();
    const t = useTranslator();
    const instructions = $props.id();

    const keyLabel = $derived(component.keyLabel ?? t('forms.fields.key_value.key'));
    const valueLabel = $derived(component.valueLabel ?? t('forms.fields.key_value.value'));
    const ordered = $derived(!!component.reorderable);
    const readOnly = $derived(!!component.readOnly || holdsNested(value));
    const locked = $derived(disabled || readOnly);
    const sortable = $derived(ordered && !locked);
    const buttons = $derived(sortable && !component.withoutReorderingButtons);

    const toValue = (rows: Row[]) =>
        keyValueOf(
            rows.map((row) => [row.key, row.value]),
            ordered,
        );

    // As the user edits them, until a value that they don't write, such as a reset one, replaces them.
    let held = $state.raw(untrack(() => toRows(value)));
    const rows = $derived(sameJson(toValue(held), keyValueOf(keyValuePairs(value), ordered)) ? held : toRows(value));
    const faults = $derived(locked ? [] : keyFaults(rows.map((row) => [row.key, row.value])));
    const ids = $derived(rows.map((row) => String(row.id)));

    function write(next: Row[]) {
        held = next;
        onChange(toValue(next));
    }

    let root = $state<HTMLElement>();
    const { focusAdded, focusAfter } = useItemFocus(
        () => root,
        () => ids,
    );
    const offerBack = useOfferBack<Row>(instructions, (index, row) => {
        focusAdded(String(row.id));
        write([...rows.slice(0, index), row, ...rows.slice(index)]);
    });

    function add() {
        const row = { id: (lastRow += 1), key: '', value: '' };
        focusAdded(String(row.id));
        held = [...rows, row];
    }

    function remove(index: number) {
        const row = rows[index];
        const name = nameOf(row, index);
        focusAfter(index);
        write(rows.filter((other) => other !== row));
        offerBack(index, row, name);
    }

    const nameOf = (row: Row, index: number) =>
        isBlankText(row.key) ? t('forms.fields.key_value.row', { position: index + 1 }) : row.key;
</script>

{#snippet line(key: string, handle?: { value: string; instructions: string })}
    {const index = $derived(ids.indexOf(key))}
    {const row = $derived(rows[index])}
    {#if row}
        <KeyValueRow
            {row}
            {index}
            name={nameOf(row, index)}
            {keyLabel}
            {valueLabel}
            {component}
            id={index === 0 ? id : undefined}
            keyLocked={readOnly || (!!component.withoutEditingKeys && !!row.stored)}
            valueLocked={readOnly || !!component.withoutEditingValues}
            fault={faults[index]}
            faultId={errorId(`${id}-row-${row.id}`)}
            deletable={!locked && !component.withoutDeleting}
            {buttons}
            {handle}
            {ariaDescribedBy}
            invalid={!!error}
            {disabled}
            onEdit={(part, text) => write(rows.map((other, at) => (at === index ? { ...other, [part]: text } : other)))}
            {onBlur}
            onRemove={() => remove(index)}
        />
    {/if}
{/snippet}

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
    bind:this={root}
    tabindex={-1}
    role="group"
    aria-labelledby={`${id}-legend`}
    class="@container grid gap-2 outline-none"
>
    {#if rows.length > 0 && sortable}
        <SortableList
            keys={ids}
            class="grid grid-cols-[auto_1fr_1fr_auto] gap-2"
            onReorder={(keys) => write(keys.map((key) => rows[ids.indexOf(key)]))}
        >
            {#snippet children(order)}
                <div aria-hidden="true" class={HEADING}>
                    <span></span>
                    <span>{keyLabel}</span>
                    <span>{valueLabel}</span>
                </div>
                {#each order as key (key)}
                    <SortableItem value={key} data-item="" class={LINE}>
                        {@render line(key, { value: key, instructions })}
                    </SortableItem>
                {/each}
            {/snippet}
        </SortableList>
    {:else if rows.length > 0}
        <div class="grid grid-cols-[1fr_1fr_auto] gap-2">
            <div aria-hidden="true" class={HEADING}>
                <span>{keyLabel}</span>
                <span>{valueLabel}</span>
            </div>
            {#each ids as key (key)}
                <div data-item="" class={LINE}>{@render line(key)}</div>
            {/each}
        </div>
    {/if}
    {#if !locked && !component.withoutAdding}
        <Button
            id={rows.length === 0 ? id : undefined}
            type="button"
            variant="outline"
            size="sm"
            class="w-fit"
            data-item-add=""
            onclick={add}
        >
            <PlusIcon aria-hidden="true" data-icon="inline-start" />
            {t('forms.fields.key_value.add')}
        </Button>
    {/if}
</div>
{#if sortable}<SortableInstructions id={instructions} />{/if}
