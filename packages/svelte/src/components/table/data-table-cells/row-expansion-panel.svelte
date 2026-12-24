<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const RowExpansion = lazyPart(
        () => import('@/components/table/data-table-expansion/row-expansion.svelte'),
        'RowExpansion',
    );
</script>

<script lang="ts">
    import Suspense from '@/components/suspense.svelte';
    import { useRow, useRows } from './context';

    // A row's expansion, with the entries it shows, loads as it first shows.
    const rows = useRows();
    const row = useRow();
</script>

{#if row().expanded}
    {#if rows.drawExpansion}
        <div id={rows.expansionId(row().key)} data-without-click="">{@render rows.drawExpansion(row().record)}</div>
    {:else if rows.infolist}
        <Suspense>
            <RowExpansion
                id={rows.expansionId(row().key)}
                infolist={rows.infolist}
                url={rows.listBase}
                recordKey={row().key}
                title={row().title}
            />
        </Suspense>
    {/if}
{/if}
