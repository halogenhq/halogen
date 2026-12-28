<script lang="ts">
    import MoreHorizontalIcon from '@lucide/svelte/icons/more-horizontal';
    import { keepFocus } from '@ui-sdk/core';
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { DropdownMenu, DropdownMenuContent, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
    import { useTranslator } from '@/lib/i18n';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';

    // A row's own menu, whose items do what a drag does for who can't drag.
    let { title, children }: { title: string; children: Snippet } = $props();
    const t = useTranslator();
    const phone = useIsBelow(() => 'sm');
    let trigger: HTMLElement | undefined;
    // Unset until its first use, which keeps the menu of a row that nobody opens asleep.
    let isOpen = $state<boolean>();

    function hold(element: HTMLElement) {
        trigger = element;
        return () => (trigger = undefined);
    }
    // A row that moves takes its menu's button along in the page, which drops the focus that the closing menu gave back.
    function keep(open: boolean) {
        if (!open) keepFocus(() => trigger);
    }
    // A move that can't be made twice disables or removes its item before the item closes the menu.
    function close({ target }: MouseEvent) {
        if (!isOpen || !(target as Element).closest('[role="menuitem"]')) return;
        isOpen = false;
        keep(false);
    }
</script>

<div class="flex justify-end">
    <DropdownMenu bind:open={isOpen} presentation={phone.current ? 'sheet' : 'popover'} onOpenChange={keep}>
        <DropdownMenuTrigger {@attach hold}>
            {#snippet render({ props })}
                <Button variant="ghost" size="icon-sm" {...props} aria-label={t('table.actions.open_for', { title })}>
                    <MoreHorizontalIcon aria-hidden="true" />
                </Button>
            {/snippet}
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" class="responsive-dialog data-[presentation=popover]:w-max!" onclick={close}>
            {@render children()}
        </DropdownMenuContent>
    </DropdownMenu>
</div>
