<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The handle that sizes a docked panel comes with the first panel that opens.
    const SidePanelHandle = lazyPart(() => import('@/components/patterns/side-panel-handle.svelte'), 'SidePanelHandle');

    // In pixels, until the user drags the panel to another width, which the browser keeps.
    const WIDTH = 400;
</script>

<script lang="ts">
    import { readJson, userStorageKey, writeJson } from '@halogenhq/core';
    import { DialogContent } from '@ui-sdk/svelte/dialog';
    import { getContext, untrack, type Snippet } from 'svelte';
    import Suspense from '@/components/suspense.svelte';
    import { Sheet, SheetContent } from '@/components/ui/sheet';
    import { useDirection } from '@/lib/i18n';
    import { useAuth, usePanel } from '@/lib/panel-context.svelte';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useCloseOnVisit } from '@/lib/use-close-on-visit.svelte';
    import { useCoversWindowBottom } from '@/lib/use-covers-window-bottom.svelte';
    import { useShellSidebar } from '@/lib/use-shell-sidebar.svelte';
    import { SIDE_PANEL, type Place } from './context.svelte';
    import SidePanelContent from './side-panel-content.svelte';

    // Where the side panel docks beside `children`, the page.
    let { children }: { children: Snippet } = $props();
    const place = getContext<Place>(SIDE_PANEL);
    const shell = useShellSidebar();
    const isOpen = $derived(place.opened !== null);
    const close = () => void (place.opened = null);

    const auth = useAuth();
    const panel = usePanel();
    const widthKey = $derived(
        userStorageKey('side-panel-width', { auth: auth.current, panel: panel.current }, panel.current.path),
    );
    let width = $state(untrack(() => readJson<number>(widthKey)) ?? WIDTH);
    const uid = $props.id();
    const panelId = `${uid}-panel`;
    const titleId = `${uid}-title`;

    const phone = useIsBelow(() => 'sm');
    const direction = useDirection();
    useCoversWindowBottom(() => shell.overPage && isOpen);
    useCloseOnVisit(
        () => shell.overPage && isOpen,
        () => {
            if (!place.isHeld) close();
        },
    );

    // The focus goes to the panel as one opens, so that a screen reader reads where it is, and back to what opened it as
    // it closes, when the focus was in it.
    const openedId = $derived(place.opened?.id);
    $effect(() => {
        if (!openedId) return;
        const opener = document.activeElement as HTMLElement | null;
        const title = document.querySelector<HTMLElement>('[data-side-panel-title]');
        title?.focus();
        const region = title?.closest('section, [data-halogen-sheet]');
        return () => {
            const focused = document.activeElement;
            if (focused === document.body || (focused && region?.contains(focused)) || !focused?.isConnected) {
                opener?.focus();
            }
        };
    });

    // A toast at the window's end sits beside the panel rather than over its composer: `toast.css` moves the toasts'
    // region by the room that the panel takes from that edge (`--side-panel-inset`). A phone's sheet takes the whole
    // window, so its toasts drop from the top instead.
    $effect(() => {
        const element = place.panel;
        if (!element || (shell.overPage && phone.current)) return;
        const rtl = direction.current === 'rtl';
        const root = document.documentElement;
        const measure = () => {
            const { left, right } = element.getBoundingClientRect();
            root.style.setProperty('--side-panel-inset', `${Math.max(0, rtl ? right : root.clientWidth - left)}px`);
        };
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        observer.observe(root);
        return () => {
            observer.disconnect();
            root.style.removeProperty('--side-panel-inset');
        };
    });
</script>

<div class="flex min-w-0 flex-1">
    <!-- The page's column cuts what bleeds out of it, as the action bar's backdrop, at the docked panel. -->
    <div class="flex min-w-0 flex-1 flex-col overflow-x-clip">{@render children()}</div>
    {#if !shell.overPage && isOpen}
        <section
            id={panelId}
            aria-labelledby={titleId}
            style:width="{width}px"
            style:block-size="calc(100svh - var(--header-height))"
            class="sticky top-(--header-height) flex max-w-1/2 shrink-0 flex-col self-start border-s bg-card text-sm text-card-foreground print:hidden"
        >
            <Suspense>
                <SidePanelHandle
                    bind:width
                    panel={panelId}
                    onWidthCommit={(next: number) => writeJson(widthKey, next)}
                />
            </Suspense>
            <SidePanelContent {titleId} />
        </section>
    {/if}
</div>
{#if shell.overPage && isOpen}
    <Sheet bind:open={() => true, (next) => !next && close()} modal={phone.current} closeOnOutsidePress={false}>
        {#if phone.current && place.opened?.isSheet}
            <SheetContent
                side="bottom"
                showCloseButton={false}
                initialFocus="[data-side-panel-title]"
                data-halogen-sheet=""
                class="top-12 gap-0 rounded-t-xl bg-card safe-area-pad pt-0 text-card-foreground data-[side=bottom]:bottom-(--keyboard-inset)"
            >
                <SidePanelContent {titleId} isDialog />
            </SheetContent>
        {:else}
            <!--
                The registry's SheetContent always draws a backdrop, which would cover the page that a non-modal sheet
                leaves usable, so the sheet's content is UI SDK's, without one.
            -->
            <DialogContent
                initialFocus="[data-side-panel-title]"
                data-halogen-sheet=""
                style="--side-panel-width: {width}px"
                class="fixed inset-0 bottom-(--keyboard-inset) flex flex-col bg-card safe-area-pad text-sm text-card-foreground shadow-lg sm:start-auto sm:w-(--side-panel-width) sm:max-w-1/2 sm:border-s sm:ps-0"
            >
                <SidePanelContent {titleId} isDialog />
            </DialogContent>
        {/if}
    </Sheet>
{/if}
