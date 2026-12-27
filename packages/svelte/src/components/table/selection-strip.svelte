<script lang="ts">
    import { isSelecting } from '@halogenhq/core/table';
    import { getContext, type Snippet } from 'svelte';
    import { useRows } from '@/components/table/data-table-cells';
    import { useIsOnCard } from '@/components/table/list-frame';
    import { SELECTION_PLACE, type SelectionPlace } from '@/components/table/selection-place';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // Cards have no header to hold the page's checkbox and the selection's bar, so a row over them does. It shows before a
    // record is selected too, so that selecting one moves no card.
    let {
        sticky,
        below,
        selectPage,
    }: {
        // Under the page's top bar as the list scrolls, but in a dialog, whose rows scroll under its own heading.
        sticky: boolean;
        // Under a board, whose cards then stay in place as it shows, at the window's end, over a phone's bar of page actions.
        below?: boolean;
        // The page's checkbox, which a list without a selectable record leaves out.
        selectPage?: Snippet;
    } = $props();
    const t = useTranslator();
    const rows = useRows();
    const bar = getContext<SelectionPlace>(SELECTION_PLACE);
    function setBar(element: HTMLElement) {
        bar.element = element;
        return () => (bar.element = null);
    }
    const isOnCard = useIsOnCard();
    const isBand = $derived(isOnCard && !below);
    const selecting = $derived(bar.shows && isSelecting(rows.selected));
</script>

<div
    class={cn(
        'flex h-9 min-w-0 items-center gap-2 print:hidden',
        isBand && 'h-11 border-t bg-card-muted px-4',
        !selectPage && !selecting && 'hidden',
        selecting && sticky && !below && cn('sticky top-(--sticky-offset) z-10', !isBand && 'bg-background'),
        selecting &&
            below &&
            'sticky bottom-(--toast-offset-bottom) z-10 mx-4 h-auto rounded-xl border bg-popover p-1.5 shadow-lg',
    )}
    data-list-selection={selecting && sticky && !below ? '' : undefined}
>
    {#if selectPage}
        <label class="flex flex-none items-center gap-2 text-sm text-muted-foreground">
            {@render selectPage()}
            {#if !selecting}
                {t('table.selection.select_page')}
            {/if}
        </label>
    {/if}
    {#if bar.shows}
        <div class="flex min-w-0 flex-1 empty:hidden" {@attach setBar}></div>
    {/if}
</div>
