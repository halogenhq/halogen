<script lang="ts">
    import type { Dashboard, Widget } from '@halogenhq/core';
    import {
        gridWidth,
        menuBeside,
        removeWidget,
        resizeWidget,
        widgetLabel,
        widthChoices,
        type LayoutChange,
    } from '@halogenhq/core/dashboard-layout';
    import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
    import { announce } from '@ui-sdk/core';
    import { Button } from '@/components/patterns/button';
    import { NameTip } from '@/components/patterns/tip';
    import {
        DropdownMenu,
        DropdownMenuContent,
        DropdownMenuGroup,
        DropdownMenuItem,
        DropdownMenuLabel,
        DropdownMenuRadioGroup,
        DropdownMenuRadioItem,
        DropdownMenuSeparator,
        DropdownMenuTrigger,
    } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';

    let {
        dashboard,
        widget,
        isFirst,
        isLast,
        arrange,
        onMove,
    }: {
        dashboard: Dashboard;
        widget: Widget;
        isFirst: boolean;
        isLast: boolean;
        arrange: (change: LayoutChange) => void;
        onMove: (by: 1 | -1) => void;
    } = $props();
    const t = useTranslator();
    const phone = useIsBelow(() => 'sm');
    const label = $derived(widgetLabel(widget));
    let trigger: HTMLElement | null = null;
    // What takes the focus as the menu closes, once the widget has left with its menu.
    let next: HTMLElement | null = null;
    let width = $state(0);
    const widths = $derived(widthChoices(dashboard.columns, widget, width, t));

    function hold(element: HTMLElement) {
        trigger = element;
        return () => (trigger = null);
    }
    function resize(chosen: unknown) {
        const choice = widths.choices.find(({ value }) => value === chosen);
        if (!choice) return;
        arrange(resizeWidget(widget.name, choice.span));
        announce(t('widgets.layout.resized', { label, width: choice.label }));
    }
    function remove() {
        next = menuBeside(trigger);
        arrange(removeWidget(widget.name));
        announce(t('widgets.layout.removed', { label }));
    }
</script>

<DropdownMenu
    presentation={phone.current ? 'sheet' : 'popover'}
    onOpenChange={(open: boolean) => {
        if (open) width = gridWidth(trigger);
    }}
>
    <NameTip name={t('widgets.layout.menu', { label })}>
        {#snippet render({ props })}
            <DropdownMenuTrigger {...props} {@attach hold} data-widget-menu="">
                {#snippet render({ props })}
                    <Button {...props} variant="ghost" size="icon-sm"><EllipsisIcon aria-hidden="true" /></Button>
                {/snippet}
            </DropdownMenuTrigger>
        {/snippet}
    </NameTip>
    <DropdownMenuContent
        class="responsive-dialog data-[presentation=popover]:w-44"
        align="end"
        finalFocus={() => next ?? trigger}
    >
        {#if widths.choices.length > 0}
            <DropdownMenuGroup>
                <DropdownMenuLabel>{t('widgets.layout.width')}</DropdownMenuLabel>
                <DropdownMenuRadioGroup bind:value={() => widths.value, resize}>
                    {#each widths.choices as choice (choice.value)}
                        <DropdownMenuRadioItem value={choice.value} closeOnSelect>{choice.label}</DropdownMenuRadioItem>
                    {/each}
                </DropdownMenuRadioGroup>
            </DropdownMenuGroup>
            <DropdownMenuSeparator />
        {/if}
        <DropdownMenuItem disabled={isFirst} onSelect={() => onMove(-1)}>
            {t('widgets.layout.move_earlier')}
        </DropdownMenuItem>
        <DropdownMenuItem disabled={isLast} onSelect={() => onMove(1)}>
            {t('widgets.layout.move_later')}
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem onSelect={remove}>{t('widgets.layout.remove')}</DropdownMenuItem>
    </DropdownMenuContent>
</DropdownMenu>
