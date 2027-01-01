<script lang="ts">
    import { untrack, type ComponentProps } from 'svelte';
    import { useIsSidePanelOpen } from '@/components/patterns/side-panel';
    import { SidebarProvider } from '@/components/ui/sidebar';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';

    // Below `xl` the sidebar starts as its icons, which leaves a table its columns, until the user opens it. There the
    // page would also keep less than 480 px between the open sidebar and a docked side panel, so the sidebar collapses
    // while the panel is open, and comes back as the user left it once the panel closes. Opening it meanwhile is the
    // user's choice, which stands.
    let props: ComponentProps<typeof SidebarProvider> = $props();
    const panel = usePanel();
    let choice = $state(
        untrack(() => {
            const isCollapsed = panel.current.sidebar?.isCollapsed;
            return isCollapsed == null ? null : !isCollapsed;
        }),
    );
    let isKept = $state(false);
    const isCrowded = useIsBelow(() => 'xl');
    const isPanelOpen = useIsSidePanelOpen();
    $effect(() => {
        if (!isPanelOpen.current) isKept = false;
    });
    const isOpen = $derived(
        choice ?? !(isCrowded.current && (panel.current.sidebar?.collapsible ?? 'icon') === 'icon'),
    );
    const yields = $derived(
        isPanelOpen.current && isCrowded.current && !isKept && panel.current.sidebar?.collapsible !== 'none',
    );

    function choose(open: boolean) {
        choice = open;
        isKept = isPanelOpen.current;
    }
</script>

<SidebarProvider open={isOpen && !yields} onOpenChange={choose} {...props} />
