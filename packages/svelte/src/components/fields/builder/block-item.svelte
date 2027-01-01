<script lang="ts">
    import { errorId, type Builder, type BuilderBlock, type FormValues } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';
    import type { Fold, ListAbilities, ListEdits } from '@halogenhq/core/list-fields';
    import PencilIcon from '@lucide/svelte/icons/pencil';
    import { untrack } from 'svelte';
    import ItemButton from '@/components/fields/item-button.svelte';
    import { ItemActions, useItem } from '@/components/fields/item-list';
    import { RepeaterItem } from '@/components/fields/repeater';
    import { SortableHandle } from '@/components/fields/sortable';
    import type { FormContext } from '@/components/form/form-field';
    import GridItems from '@/components/form/form-items/grid-items.svelte';
    import Icon from '@/components/icon.svelte';
    import { useTranslator } from '@/lib/i18n';
    import { useItemContext } from '@/lib/use-item-context.svelte';

    let {
        component,
        context,
        block,
        id,
        index,
        heading,
        itemKey,
        instructions,
        collapsed,
        fold,
        editing,
        editable,
        can,
        edit,
        onEdit,
        onClone,
    }: {
        component: Builder;
        context: FormContext;
        // Nothing for a type that the builder doesn't declare.
        block?: BuilderBlock;
        id: string;
        index: number;
        heading: string;
        itemKey: string;
        // Those of the list's handles, in a list that reorders.
        instructions?: string;
        collapsed: boolean;
        fold?: Fold;
        // Shows the block's form rather than its preview.
        editing: boolean;
        editable: boolean;
        can: ListAbilities;
        edit: ListEdits<{ type?: string; data?: FormValues }>;
        onEdit: () => void;
        onClone: () => void;
    } = $props();
    const t = useTranslator();

    const { item, error, invalid } = useItem(
        untrack(() => context.store),
        () => component.name,
        () => index,
    );
    // A block that fails validation shows its form, where its errors are.
    const previewing = $derived(!!component.blockPreviews && !editing && !invalid.current);
    const inner = useItemContext(
        () => context,
        item,
        () => ({
            idPrefix: `${id}.data.`,
            fieldPath: `${context.fieldPath ?? ''}${component.name}.${block?.name}.`,
            operation: previewing ? 'view' : context.operation,
        }),
    );
</script>

{#snippet handle()}<SortableHandle value={itemKey} label={heading} instructions={instructions!} />{/snippet}
{#snippet icon()}<Icon name={block!.icon!} aria-hidden="true" class="size-4 text-muted-foreground" />{/snippet}
{#snippet actions()}
    <ItemActions
        {itemKey}
        {heading}
        {can}
        confirm={!!component.requiresDeleteConfirmation}
        {onClone}
        onRemove={() => edit.remove(index, heading)}
    >
        {#if previewing && block && editable}
            <ItemButton label={t('forms.fields.builder.edit', { label: heading })} onclick={onEdit}>
                <PencilIcon />
            </ItemButton>
        {/if}
    </ItemActions>
{/snippet}

<RepeaterItem
    {heading}
    collapsible={!!component.collapsible}
    {collapsed}
    {fold}
    invalid={invalid.current}
    error={error.current}
    errorId={errorId(id)}
    handle={instructions ? handle : undefined}
    icon={component.blockIcons && block?.icon ? icon : undefined}
    {actions}
>
    {#if block}
        <GridItems components={block.children} columns={gridColumns(block.columns ?? {})} context={inner.current} />
    {/if}
</RepeaterItem>
