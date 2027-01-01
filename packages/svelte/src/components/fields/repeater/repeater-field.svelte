<script module lang="ts">
    import { LEGEND_ROW } from '@/components/fields/field-label';
    import { cn } from '@/lib/cn';

    // An empty list is one line, its label and its Add button.
    const EMPTY = cn(LEGEND_ROW, 'justify-between [&>[role=alert]]:basis-full [&>p]:basis-full');
</script>

<script lang="ts">
    import { errorId, initialValues, shownFields, type FormValues } from '@halogenhq/core';
    import { choiceLayout, gridColumns } from '@halogenhq/core/grid';
    import { foldsTogether, listAbilities, itemsOf, type Fold } from '@halogenhq/core/list-fields';
    import { untrack } from 'svelte';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import {
        AddButton,
        FoldButtons,
        ItemList,
        useItemKeys,
        useListEdits,
        type ListFieldProps,
    } from '@/components/fields/item-list';
    import { SortableInstructions } from '@/components/fields/sortable';
    import { SharedTips } from '@/components/patterns/tip';
    import { FieldError, FieldSet } from '@/components/ui/field';
    import { TableBody } from '@/components/ui/table';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import CardItem from './card-item.svelte';
    import RepeaterTable from './repeater-table.svelte';
    import type { RowProps } from './row.svelte';
    import TableItem from './table-item.svelte';

    // An item's fields evaluate their conditions over the item, and show the server's errors under their path, such as
    // `members.1.name`. A collapsed item keeps its fields mounted, and expands when one of them has an error or fails
    // the browser's validation.
    let { component, context, id, error, disabled }: ListFieldProps<'Repeater'> = $props();
    const store = untrack(() => context.store);
    const t = useTranslator();
    const instructions = $props.id();
    let root = $state<HTMLElement>();
    let fold = $state.raw<Fold>();

    const count = useFormSelector(store, (form) => itemsOf(form, component.name).length);
    const keys = useItemKeys(store, () => component.name);
    const can = $derived(
        listAbilities(component, disabled, component.maxItems != null && count.current >= component.maxItems),
    );
    const edit = useListEdits<FormValues>(
        instructions,
        store,
        () => component,
        () => keys.current,
        () => root,
    );
    const add = (index: number) =>
        edit.insert(index, initialValues(shownFields(component.children, context.operation)));
    const clone = (index: number) =>
        edit.insert(index + 1, structuredClone(store.item(component.name, index).getSnapshot().values));

    const row = (index: number, itemKey: string, sortable: boolean): RowProps => ({
        component,
        context,
        id: `${id}.${index}`,
        index,
        can,
        edit,
        clone,
        itemKey,
        instructions: sortable ? instructions : undefined,
    });

    const grid = $derived(component.grid && !component.simple ? gridColumns(component.grid) : undefined);
    const layout = $derived(
        grid
            ? choiceLayout(grid)
            : { className: cn('grid grid-cols-1', component.compact ? 'gap-2' : 'gap-3'), style: undefined },
    );
</script>

<!-- A fieldset is at least as wide as its content, and an item's header doesn't wrap: on a phone the items would widen the
field past its column rather than cut their headings short. -->
<FieldSet
    data-invalid={!!error}
    data-empty={count.current === 0 || undefined}
    class={cn('min-w-0', count.current === 0 && EMPTY)}
>
    <FieldHeading {id} {component} legendId={`${id}-legend`} />
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div
        bind:this={root}
        tabindex={-1}
        role="group"
        aria-labelledby={`${id}-legend`}
        class="grid grid-cols-1 gap-3 outline-none"
    >
        {#if foldsTogether(component, count.current)}<FoldButtons onFold={(next) => (fold = next)} />{/if}
        {#if count.current > 0}
            <SharedTips>
                {#if component.table?.length}
                    <RepeaterTable {component} {can}>
                        <ItemList keys={keys.current} reorderable={can.reorder} onReorder={edit.reorder}>
                            {#snippet render({ props, children, state })}
                                <TableBody {...props} class="@max-xl/rows:block">
                                    {@render children?.(state)}
                                </TableBody>
                            {/snippet}
                            {#snippet item(index, key, sortable)}
                                <TableItem row={row(index, key, sortable)} />
                            {/snippet}
                        </ItemList>
                    </RepeaterTable>
                {:else}
                    <ItemList
                        keys={keys.current}
                        reorderable={can.reorder}
                        orientation={grid ? 'grid' : 'vertical'}
                        class={layout.className}
                        style={layout.style ? styleOf(layout.style) : undefined}
                        onReorder={edit.reorder}
                    >
                        {#snippet item(index, key, sortable)}
                            <CardItem
                                row={row(index, key, sortable)}
                                collapsed={!!component.collapsed && keys.initial.has(key)}
                                {fold}
                                addsBetween={can.add && !!component.addBetween && !grid && index < count.current - 1}
                                onAdd={() => add(index + 1)}
                            />
                        {/snippet}
                    </ItemList>
                {/if}
            </SharedTips>
        {/if}
        {#if can.add}
            <AddButton id={count.current === 0 ? id : undefined} onclick={() => add(count.current)}>
                {component.addActionLabel ?? t('forms.fields.repeater.add', { label: component.label })}
            </AddButton>
        {/if}
    </div>
    {#if can.reorder}<SortableInstructions id={instructions} />{/if}
    <FieldHelperText {id} {component} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</FieldSet>
