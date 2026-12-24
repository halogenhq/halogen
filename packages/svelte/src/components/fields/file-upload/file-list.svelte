<script lang="ts">
    import type { FileUpload } from '@halogenhq/core';
    import { SortableList } from '@/components/fields/sortable';
    import type { FileOpeners } from '@/components/files/use-file-viewer.svelte';
    import { cn } from '@/lib/cn';
    import ComingFiles from './coming-files.svelte';
    import FileRow from './file-row.svelte';
    import type { Editing, FileItemValue, Pending } from './files';

    let {
        component,
        items,
        editing,
        pending,
        layout,
        instructions,
        removable,
        openerOf,
        onReorder,
        onRemove,
        onDismiss,
    }: {
        component: FileUpload;
        items: FileItemValue[];
        editing: Editing[];
        pending: Pending[];
        layout: string;
        // The id of the list's instructions, while its files may move.
        instructions?: string;
        removable: boolean;
        openerOf: (item: FileItemValue) => ReturnType<FileOpeners['opener']> | undefined;
        onReorder: (values: string[]) => void;
        onRemove: (value: string) => void;
        onDismiss: (file: Pending) => void;
    } = $props();
    const values = $derived(items.map(({ value }) => value));
    const ordered = (order: string[]) => order.flatMap((value) => items.find((item) => item.value === value) ?? []);

    // The files hold no error of the field's, whose colour they would take.
    const classes = $derived(
        cn(
            'text-foreground',
            layout === 'grid' ? 'grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-4' : 'flex flex-col gap-2',
        ),
    );

    function move(value: string, by: number) {
        const next = [...values];
        const from = next.indexOf(value);
        next.splice(from + by, 0, ...next.splice(from, 1));
        onReorder(next);
    }
</script>

{#snippet rows(files: FileItemValue[])}
    {#each files as item (item.value)}
        <FileRow
            {item}
            {component}
            {layout}
            open={openerOf(item)}
            {instructions}
            {removable}
            isFirst={values[0] === item.value}
            isLast={values.at(-1) === item.value}
            onMove={(by) => move(item.value, by)}
            onRemove={() => onRemove(item.value)}
        />
    {/each}
    <ComingFiles {editing} {pending} {layout} {onDismiss} />
{/snippet}

{#if instructions}
    <SortableList keys={values} orientation={layout === 'grid' ? 'grid' : 'vertical'} {onReorder}>
        {#snippet render({ props, children, state })}
            <ul {...props} class={classes}>{@render children?.(state)}</ul>
        {/snippet}
        {#snippet children(order)}{@render rows(ordered(order))}{/snippet}
    </SortableList>
{:else}
    <ul class={classes}>{@render rows(items)}</ul>
{/if}
