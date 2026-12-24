<script lang="ts">
    import MoreHorizontalIcon from '@lucide/svelte/icons/more-horizontal';
    import { Button } from '@/components/patterns/button';
    import type { RowState } from '@/components/table/data-table-cells';
    import { DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import type { CardMenuController } from './controller';

    let {
        state: row,
        controller,
        selectsOnly,
    }: {
        state: RowState;
        controller: CardMenuController;
        // Whether the menu would hold Select alone, which only a finger is offered, until a card is selected.
        selectsOnly: boolean;
    } = $props();
    const t = useTranslator();
    const trigger: { current: HTMLElement | null } = { current: null };
    function setTrigger(element: HTMLElement) {
        trigger.current = element;
        return () => (trigger.current = null);
    }
    const payload = $derived({ key: row.key, trigger });
</script>

<DropdownMenuTrigger {@attach setTrigger} {controller} {payload}>
    {#snippet render({ props })}
        <Button
            class={cn(selectsOnly && 'group-data-selecting/board:invisible pointer-fine:hidden')}
            variant="ghost"
            size="icon-xs"
            {...props}
            aria-label={t('table.actions.open_for', { title: row.title })}
        >
            <MoreHorizontalIcon class="size-4" aria-hidden="true" />
        </Button>
    {/snippet}
</DropdownMenuTrigger>
