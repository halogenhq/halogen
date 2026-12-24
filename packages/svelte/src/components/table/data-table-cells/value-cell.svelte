<script lang="ts">
    import type { Column } from '@halogenhq/core';
    import { cellUrl, isEditableColumn, isWithoutClick, recordLinkColumn } from '@halogenhq/core/table';
    import type { Snippet } from 'svelte';
    import { ColumnCell } from '@/components/columns/column-cell';
    import CellUrl from './cell-url.svelte';
    import { useRow, useRows } from './context';
    import RowLink from './row-link.svelte';

    // The row takes the focus, and Enter on it follows the link that the row's link column holds, as a click does.
    let {
        column,
        value,
        truncate,
        withoutDescription,
    }: { column: Column; value: unknown; truncate?: boolean; withoutDescription?: boolean } = $props();
    const rows = useRows();
    const row = useRow();
    const url = $derived(rows.withoutLinks ? undefined : cellUrl(row().record, column.name));
    const action = $derived(
        !url && 'action' in column && typeof column.action === 'string'
            ? rows.columnAction(row(), column.action)
            : null,
    );
    const target = $derived(column.name === recordLinkColumn(rows.linkColumns, row().record) ? row().target : null);
    const editable = $derived(isEditableColumn(column));
    const hasOwnClick = $derived(isWithoutClick(column) || editable || !!url);
    const cell = $derived({
        column,
        value,
        record: row().record,
        edit: editable ? rows.edit(row(), column.name) : undefined,
        truncate,
        withoutDescription,
    });
    const link = $derived(url ? cellLink : action ? actionLink : target ? rowLink : undefined);
</script>

{#snippet cellLink(content: Snippet)}
    {#if url}
        <CellUrl {url} newTab={'openUrlInNewTab' in column && column.openUrlInNewTab === true}>
            {@render content()}
        </CellUrl>
    {/if}
{/snippet}

{#snippet actionLink(content: Snippet)}
    <button
        class="cursor-pointer rounded-sm text-start hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        type="button"
        onclick={(event) => action?.run(event.currentTarget)}
    >
        {@render content()}<span class="sr-only">: {action?.label}</span>
    </button>
{/snippet}

{#snippet rowLink(content: Snippet)}
    {#if target}<RowLink {target} focusable={rows.focusableLinks}>{@render content()}</RowLink>{/if}
{/snippet}

{#if hasOwnClick}
    <div data-without-click="" class="max-w-full min-w-0"><ColumnCell {...cell} {link} /></div>
{:else}
    <ColumnCell {...cell} {link} />
{/if}
