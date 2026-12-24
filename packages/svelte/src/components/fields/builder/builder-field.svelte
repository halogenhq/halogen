<script lang="ts">
    import { errorId, initialValues, isObject, shownFields, type BuilderBlock, type FormValues } from '@halogenhq/core';
    import { listAbilities } from '@halogenhq/core/list-fields';
    import PlusIcon from '@lucide/svelte/icons/plus';
    import { untrack } from 'svelte';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import ItemButton from '@/components/fields/item-button.svelte';
    import {
        AddButton,
        ItemList,
        itemsOf,
        ListItem,
        useItemKeys,
        useListEdits,
        type ListFieldProps,
    } from '@/components/fields/item-list';
    import { SortableInstructions } from '@/components/fields/sortable';
    import { SharedTips } from '@/components/patterns/tip';
    import { FieldError, FieldSet } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import { useFormSelector } from '@/lib/use-form-store.svelte';
    import BlockItem from './block-item.svelte';
    import BlockPicker from './block-picker.svelte';

    // `type` is the block type's name, and `data` the values of its fields.
    type Block = { type?: string; data?: FormValues };

    // A block's fields evaluate their conditions over its `data`, and show the server's errors under their path, such as
    // `content.1.data.title`. A block of a type that the builder doesn't declare shows no fields.
    let { component, context, id, error, disabled }: ListFieldProps<'Builder'> = $props();
    const store = untrack(() => context.store);
    const t = useTranslator();
    const instructions = $props.id();
    let root = $state<HTMLElement>();

    const types = useFormSelector(store, (form) => itemsOf(form, component.name).map(typeOf));
    const count = $derived(types.current.length);
    const keys = useItemKeys(() => count);
    let editing = $state.raw<ReadonlySet<string>>(new Set());
    const blockAt = (index: number) => component.blocks.find(({ name }) => name === types.current[index]);
    const offered = (block: BuilderBlock) =>
        block.maxItems == null || types.current.filter((type) => type === block.name).length < block.maxItems;
    const can = $derived.by(() => {
        const abilities = listAbilities(component, disabled, component.maxItems != null && count >= component.maxItems);
        return { ...abilities, add: abilities.add && component.blocks.some(offered) };
    });
    const edit = useListEdits<Block>(
        instructions,
        store,
        () => component,
        keys,
        () => root,
    );
    const showForm = (key: string) => (editing = new Set([...editing, key]));

    // The block's form shows at once.
    function add(index: number, block: BuilderBlock) {
        const data = initialValues(shownFields(block.children, context.operation));
        showForm(edit.insert(index, { type: block.name, data }));
    }

    function clone(index: number) {
        edit.insert(index + 1, structuredClone(itemsOf(store.getSnapshot(), component.name)[index] as Block));
    }

    function typeOf(item: unknown): string {
        return isObject(item) ? String(item.type ?? '') : '';
    }

    const addLabel = $derived(component.addActionLabel ?? t('forms.fields.repeater.add', { label: component.label }));
    function headingOf(index: number) {
        const label = blockAt(index)?.label ?? types.current[index];
        return t('forms.fields.builder.item', { label, position: index + 1 });
    }
    function canClone(index: number) {
        const block = blockAt(index);
        return can.clone && !!block && offered(block);
    }
</script>

<FieldSet data-invalid={!!error} class="min-w-0">
    <FieldHeading {id} {component} legendId={`${id}-legend`} />
    <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
    <div
        bind:this={root}
        tabindex={-1}
        role="group"
        aria-labelledby={`${id}-legend`}
        class="grid grid-cols-1 gap-3 outline-none"
    >
        {#if count > 0}
            <SharedTips>
                <ItemList
                    keys={keys.current}
                    reorderable={can.reorder}
                    class="grid grid-cols-1 gap-3"
                    onReorder={edit.reorder}
                >
                    {#snippet item(index, key, sortable)}
                        <ListItem value={key} {sortable}>
                            <BlockItem
                                id={`${id}.${index}`}
                                {component}
                                {context}
                                block={blockAt(index)}
                                {index}
                                {count}
                                heading={headingOf(index)}
                                itemKey={key}
                                instructions={sortable ? instructions : undefined}
                                collapsed={!!component.collapsed && keys.initial.has(key)}
                                editing={editing.has(key)}
                                editable={!disabled}
                                can={{ ...can, clone: canClone(index) }}
                                {edit}
                                onEdit={() => showForm(key)}
                                onClone={() => clone(index)}
                            />
                            {#if can.add && component.addBetween && index < count - 1}
                                <div class="flex justify-center pt-3">
                                    <BlockPicker {component} {offered} onPick={(block) => add(index + 1, block)}>
                                        {#snippet trigger(props)}
                                            <ItemButton
                                                {...props}
                                                label={t('forms.fields.repeater.add_between', {
                                                    label: headingOf(index),
                                                })}
                                            >
                                                <PlusIcon aria-hidden="true" />
                                            </ItemButton>
                                        {/snippet}
                                    </BlockPicker>
                                </div>
                            {/if}
                        </ListItem>
                    {/snippet}
                </ItemList>
            </SharedTips>
        {/if}
        {#if can.add}
            <BlockPicker {component} {offered} onPick={(block) => add(count, block)}>
                {#snippet trigger(props)}
                    <AddButton {...props} id={count === 0 ? id : props.id}>{addLabel}</AddButton>
                {/snippet}
            </BlockPicker>
        {/if}
    </div>
    {#if can.reorder}<SortableInstructions id={instructions} />{/if}
    <FieldHelperText {id} {component} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</FieldSet>
