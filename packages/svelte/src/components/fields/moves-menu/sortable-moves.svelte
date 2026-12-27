<script lang="ts">
    import { SortableMove } from '@/components/fields/sortable';
    import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';

    // The two moves of a list's item.
    let { value }: { value: string } = $props();
    const t = useTranslator();
</script>

{#each [-1, 1] as by (by)}
    <SortableMove item={value} {by}>
        {#snippet render({ props, state })}
            <DropdownMenuItem {...props} disabled={state.disabled}>
                {t(by < 0 ? 'table.reorder.move_up' : 'table.reorder.move_down')}
            </DropdownMenuItem>
        {/snippet}
    </SortableMove>
{/each}
