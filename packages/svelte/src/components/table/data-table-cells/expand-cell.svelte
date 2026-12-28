<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    const ExpandToggle = lazyPart(
        () => import('@/components/table/data-table-expansion/expand-toggle.svelte'),
        'ExpandToggle',
    );
</script>

<script lang="ts">
    import Suspense from '@/components/suspense.svelte';
    import { Skeleton } from '@/components/ui/skeleton';
    import { useRow, useRows } from './context';

    // `inline` on a card's first line, which its triggers keep to.
    let { inline }: { inline?: boolean } = $props();
    const rows = useRows();
    const row = useRow();
</script>

{#if row().expands}
    <Suspense>
        <ExpandToggle
            expanded={row().expanded}
            controls={rows.expansionId(row().key)}
            title={row().title}
            {inline}
            onToggle={() => rows.toggleExpanded(row().key)}
        />
        {#snippet fallback()}
            <Skeleton class={inline ? 'size-6' : 'size-7'} />
        {/snippet}
    </Suspense>
{/if}
