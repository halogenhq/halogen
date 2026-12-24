<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const EditableCell = lazyPart(() => import('@/components/columns/editable-cell.svelte'), 'EditableCell');
</script>

<script lang="ts">
    import { isBuiltinColumn, type Column, type ResourceRecord, type TextColumn } from '@halogenhq/core';
    import { isCustomColumn } from '@halogenhq/core/table';
    import CellLink, { type CellLinkSnippet } from '@/components/columns/cell-link.svelte';
    import type { CellEdit } from '@/components/columns/cell-write';
    import { ColorColumnCell } from '@/components/columns/color-column';
    import { IconColumnCell } from '@/components/columns/icon-column';
    import { ImageColumnCell } from '@/components/columns/image-column';
    import { ProgressColumnCell } from '@/components/columns/progress-column';
    import { SparklineColumnCell } from '@/components/columns/sparkline-column';
    import { cellDescription, TextColumnCell } from '@/components/columns/text-column';
    import Suspense from '@/components/suspense.svelte';
    import HostColumnCell from './host-column.svelte';
    import PendingControl from './pending-control.svelte';

    let {
        column,
        value,
        record,
        edit,
        truncate,
        withoutDescription = false,
        link,
    }: {
        column: Column;
        value: unknown;
        record: ResourceRecord;
        // `null` where the user may not change the record.
        edit?: CellEdit | null;
        truncate?: boolean;
        // A card draws its title's description itself.
        withoutDescription?: boolean;
        // Wraps a text or a progress cell's value, which its description and buttons stay out of, and any other cell
        // whole.
        link?: CellLinkSnippet;
    } = $props();

    // A column of a component that the renderer doesn't know shows its value as text.
    const text = $derived.by((): TextColumn => {
        const { name, label, sortable, searchable, toggleable } = column;
        return { name, label, sortable, searchable, toggleable };
    });
    const description = $derived(
        withoutDescription || (!isCustomColumn(column) && !isBuiltinColumn(column))
            ? undefined
            : cellDescription(column, record),
    );
</script>

{#if isCustomColumn(column)}
    <HostColumnCell {column} {value} {record} {description} {link} />
{:else if !isBuiltinColumn(column)}
    <TextColumnCell column={text} {value} {record} {truncate} {link} />
{:else if column.component === 'TextColumn'}
    <TextColumnCell {column} {value} {record} {truncate} {description} {link} />
{:else if column.component === 'ProgressColumn'}
    <ProgressColumnCell {column} {value} {record} {description} {link} />
{:else if column.component === 'ToggleColumn' || column.component === 'CheckboxColumn' || column.component === 'SelectColumn' || column.component === 'TextInputColumn'}
    <!-- The controls load with the first table that edits its cells. -->
    <Suspense>
        {#snippet fallback()}<PendingControl {column} {value} {record} editable={!!edit} />{/snippet}
        <EditableCell {column} {value} {record} {edit} />
    </Suspense>
{:else}
    <CellLink {link}>
        {#if column.component === 'IconColumn'}
            <IconColumnCell {column} {value} {record} linked={!!link} />
        {:else if column.component === 'ImageColumn'}
            <ImageColumnCell {column} {value} {record} />
        {:else if column.component === 'SparklineColumn'}
            <SparklineColumnCell {column} {value} {record} />
        {:else if column.component === 'ColorColumn'}
            <ColorColumnCell {column} {value} {record} />
        {/if}
    </CellLink>
{/if}
