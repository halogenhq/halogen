<script lang="ts">
    import {
        isBuiltin,
        isContent,
        isCustomEntry,
        isCustomLayout,
        isEntry,
        isLayout,
        type ColumnSpan,
        type Component,
        type Operation,
    } from '@halogenhq/core';
    import { gridColumns, type PerSize } from '@halogenhq/core/grid';
    import type { Snippet } from 'svelte';
    import { ENTRY_LABEL } from '@/components/entries/entry-label';
    import { FieldDescription } from '@/components/ui/field';
    import { Skeleton } from '@/components/ui/skeleton';
    import { cn } from '@/lib/cn';
    import FormSkeletonControl from './form-skeleton-control.svelte';

    let {
        component,
        operation,
        columns,
        fields,
    }: {
        component: Component;
        operation: Operation;
        columns: PerSize<number>;
        // A layout's own components.
        fields: Snippet<[layout: { components: Component[]; columns: PerSize<number>; fallback: ColumnSpan }]>;
    } = $props();

    const layout = $derived.by(() => {
        if (!isBuiltin(component) || !isLayout(component)) return undefined;
        // The first tab, or the first step, is the one that opens.
        const pages = component.component === 'Tabs' || component.component === 'Wizard';
        const own = 'columns' in component ? component.columns : undefined;
        return {
            isHeaded: pages || component.component === 'Section',
            components: pages ? component.children.slice(0, 1) : component.children,
            columns: own ? gridColumns(own) : columns,
            fallback: (own ? 1 : 'full') as ColumnSpan,
        };
    });
    const field = $derived(component as { label: string; hiddenLabel?: boolean; helperText?: string });
    const isOwnEntry = $derived(isCustomEntry(component) || (isBuiltin(component) && isEntry(component)));
    // A read-only form shows each field's value as an entry does, without its helper text.
    const isValue = $derived(operation === 'view' || isOwnEntry);
</script>

{#if isCustomLayout(component)}
    {@render fields({ components: component.children, columns: gridColumns({}), fallback: 'full' })}
{:else if layout}
    <div class="flex flex-col gap-6">
        {#if layout.isHeaded}<Skeleton class="h-5 w-1/3" />{/if}
        {@render fields(layout)}
    </div>
{:else if isBuiltin(component) && isContent(component)}
    <Skeleton class="h-5 w-3/4" />
{:else if !isValue && (component.component === 'Checkbox' || component.component === 'Toggle')}
    <div class="flex min-h-5 items-center gap-2 text-sm font-medium"><Skeleton class="size-4" />{field.label}</div>
{:else}
    <div class={cn('flex flex-col', isValue ? 'gap-1' : 'gap-2')}>
        {#if !field.hiddenLabel}
            <span class={isValue ? ENTRY_LABEL : 'min-h-5 text-sm leading-snug font-medium'}>{field.label}</span>
        {/if}
        {#if isValue}<Skeleton class="h-5 w-3/4" />{:else}<FormSkeletonControl {component} />{/if}
        {#if field.helperText && (isOwnEntry || !isValue)}
            <FieldDescription>{field.helperText}</FieldDescription>
        {/if}
    </div>
{/if}
