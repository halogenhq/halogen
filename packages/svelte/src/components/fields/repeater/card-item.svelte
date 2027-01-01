<script lang="ts">
    import { errorId } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';
    import type { Fold } from '@halogenhq/core/list-fields';
    import { AddBetween, ListItem } from '@/components/fields/item-list';
    import { SortableHandle } from '@/components/fields/sortable';
    import GridItems from '@/components/form/form-items/grid-items.svelte';
    import { FieldError } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';
    import RepeaterItem from './repeater-item.svelte';
    import RowActions from './row-actions.svelte';
    import { useRow, type RowProps } from './row.svelte';

    let {
        row,
        collapsed,
        fold,
        addsBetween,
        onAdd,
    }: { row: RowProps; collapsed: boolean; fold?: Fold; addsBetween: boolean; onAdd: () => void } = $props();
    const t = useTranslator();
    const shown = useRow(() => row);
    const component = $derived(row.component);
</script>

{#snippet handle()}
    <SortableHandle value={row.itemKey} label={shown.heading} instructions={row.instructions!} />
{/snippet}
{#snippet actions()}<RowActions {row} item={shown.item} heading={shown.heading} />{/snippet}
{#snippet fields()}
    <GridItems components={component.children} columns={gridColumns(component.columns)} context={shown.context} />
{/snippet}

<ListItem value={row.itemKey} sortable={row.instructions !== undefined}>
    {#if component.simple}
        <div role="group" aria-label={shown.heading} class="grid gap-1">
            <div class="flex items-start gap-1">
                {#if row.instructions}{@render handle()}{/if}
                <div class="min-w-0 flex-1">{@render fields()}</div>
                {@render actions()}
            </div>
            {#if shown.error}<FieldError id={errorId(row.id)}>{shown.error}</FieldError>{/if}
        </div>
    {:else}
        <RepeaterItem
            heading={shown.heading}
            collapsible={!!component.collapsible}
            {collapsed}
            {fold}
            compact={!!component.compact}
            invalid={shown.invalid}
            error={shown.error}
            errorId={errorId(row.id)}
            handle={row.instructions ? handle : undefined}
            {actions}
        >
            {@render fields()}
        </RepeaterItem>
    {/if}
    {#if addsBetween}
        <AddBetween label={t('forms.fields.repeater.add_between', { label: shown.heading })} onclick={onAdd} />
    {/if}
</ListItem>
