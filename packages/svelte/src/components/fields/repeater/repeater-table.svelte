<script module lang="ts">
    import type { Alignment } from '@halogenhq/core';

    const ALIGNMENTS: Record<Alignment, string> = { start: 'text-start', center: 'text-center', end: 'text-end' };
</script>

<script lang="ts">
    import type { Repeater } from '@halogenhq/core';
    import type { ListAbilities } from '@halogenhq/core/list-fields';
    import type { Snippet } from 'svelte';
    import { RequiredMark } from '@/components/fields/field-label';
    import { Table, TableHead, TableHeader, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { styleOf } from '@/lib/style';

    let { component, can, children: rows }: { component: Repeater; can: ListAbilities; children: Snippet } = $props();
    const t = useTranslator();
</script>

<div class="@container/rows overflow-hidden rounded-lg border">
    <Table class={cn('fields-fill @max-xl/rows:block', component.compact && 'text-sm')}>
        <TableHeader class="@max-xl/rows:hidden">
            <TableRow>
                {#if can.reorder}
                    <TableHead class="w-0 pe-0">
                        <span class="sr-only">{t('forms.fields.sortable.column')}</span>
                    </TableHead>
                {/if}
                <!-- The width is the column's minimum too, so that a narrow form scrolls the table sideways rather than
                squeeze a column's control. A column without one gives the row's menu of moves its place. -->
                {#each component.table ?? [] as column, index (index)}
                    <TableHead
                        class={cn(
                            column.alignment && ALIGNMENTS[column.alignment],
                            column.wrapHeader && 'whitespace-normal',
                            !column.width && (can.buttons ? 'min-w-40' : 'min-w-48'),
                        )}
                        style={column.width ? styleOf({ width: column.width, 'min-width': column.width }) : undefined}
                    >
                        <span class={cn(column.hiddenHeaderLabel && 'sr-only')}>
                            {column.label}
                        </span>{#if column.required}<RequiredMark />{/if}
                    </TableHead>
                {/each}
                <TableHead class="w-0"><span class="sr-only">{t('table.actions.label')}</span></TableHead>
            </TableRow>
        </TableHeader>
        {@render rows()}
    </Table>
</div>
