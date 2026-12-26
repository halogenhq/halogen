<script lang="ts">
    import XIcon from '@lucide/svelte/icons/x';
    import { Button } from '@/components/patterns/button';
    import { Sheet, SheetClose, SheetContent, SheetHeader, SheetTitle } from '@/components/ui/sheet';
    import { Sidebar, SidebarRail } from '@/components/ui/sidebar';
    import { useDirection, useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useCloseOnVisit } from '@/lib/use-close-on-visit.svelte';
    import { useCoversWindowBottom } from '@/lib/use-covers-window-bottom.svelte';
    import { useShellSidebar, useShortcutOverPage } from '@/lib/use-shell-sidebar.svelte';
    import SidebarBody from './sidebar-body.svelte';
    import { SIDEBAR_ID } from './sidebar-id';

    // Below its breakpoint the sidebar is a sheet over the page even when it never collapses, so that a phone or a
    // portrait tablet keeps its width for the page.
    const panel = usePanel();
    const t = useTranslator();
    const shell = useShellSidebar();
    const direction = useDirection();
    useShortcutOverPage();
    useCoversWindowBottom(() => shell.overPage && shell.openOverPage);
    useCloseOnVisit(
        () => shell.overPage && shell.openOverPage,
        () => shell.setOpenOverPage(false),
    );
    // The sidebar sits at the inline start: the left edge, or the right in a right-to-left page.
    const side = $derived(direction.current === 'rtl' ? 'right' : 'left');
    const collapsible = $derived(panel.current.sidebar?.collapsible ?? 'icon');
    // The registry gives a sidebar that never collapses no variant, which the frame beside it reads, and lets it scroll
    // away with the page.
    const fixed = $derived(
        collapsible === 'none' ? { 'data-variant': 'inset', class: 'peer sticky top-0 h-svh p-2' } : {},
    );
</script>

{#if shell.overPage}
    <Sheet bind:open={() => shell.openOverPage, (open) => shell.setOpenOverPage(open)}>
        <SheetContent
            {side}
            showCloseButton={false}
            data-halogen-sidebar=""
            data-halogen-state="expanded"
            data-sidebar="sidebar"
            data-slot="sidebar"
            data-mobile="true"
            class="w-72 gap-0 bg-sidebar p-0 text-sidebar-foreground"
        >
            <SheetHeader class="sr-only"><SheetTitle>{t('layout.sidebar.heading')}</SheetTitle></SheetHeader>
            <div class="flex h-full w-full flex-col"><SidebarBody /></div>
            <SheetClose aria-label={t('layout.close')}>
                {#snippet render({ props })}
                    <Button variant="ghost" size="icon-sm" {...props} class="absolute end-2 top-2">
                        <XIcon aria-hidden="true" />
                    </Button>
                {/snippet}
            </SheetClose>
        </SheetContent>
    </Sheet>
{:else}
    <Sidebar
        {side}
        {collapsible}
        variant="inset"
        {...fixed}
        id={SIDEBAR_ID}
        data-halogen-sidebar=""
        data-halogen-state={shell.collapsed ? 'collapsed' : 'expanded'}
        role="complementary"
        aria-label={t('layout.sidebar.heading')}
    >
        <SidebarBody />
        <!-- Its line runs beside the page's frame, between the round corners. -->
        {#if collapsible !== 'none'}
            <SidebarRail
                class="after:-ms-0.5 after:inset-y-[calc(var(--spacing)*2+var(--radius-xl))]"
                aria-label={t('layout.sidebar.toggle')}
                title={undefined}
            />
        {/if}
    </Sidebar>
{/if}
