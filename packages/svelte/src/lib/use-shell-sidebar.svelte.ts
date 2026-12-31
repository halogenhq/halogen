import { navigationPlace } from '@halogenhq/core';
import { shortcuts } from '@ui-sdk/svelte/shortcuts';
import { onMount } from 'svelte';
import { useSidebar } from '@/components/ui/sidebar';
import { usePanel } from '@/lib/panel-context.svelte';
import { useIsBelow } from '@/lib/use-breakpoint.svelte';

export const SIDEBAR_KEYS = 'mod+b';

// The registry's sidebar switches at its own `md` alone, and the panel's at its `sidebar.breakpoint`, so the shell
// decides here, and keeps the open state of the sidebar over the page in the primitive's `openMobile`, which its own
// sheet uses below `md`.
export function useShellSidebar() {
    const panel = usePanel();
    const sidebar = useSidebar();
    const isBelow = useIsBelow(() => panel.current.sidebar?.breakpoint ?? 'lg');
    const overPage = $derived(isBelow.current || sidebar.isMobile);
    return {
        get overPage() {
            return overPage;
        },
        // A sidebar that never collapses has its toggle only where it opens over the page, as a panel with its navigation
        // in the topbar does.
        get hasToggle() {
            const place = navigationPlace(panel.current);
            return place === 'sidebar'
                ? overPage || panel.current.sidebar?.collapsible !== 'none'
                : place === 'topbar' && overPage;
        },
        // Docked and collapsed to its icons or out of the page.
        get collapsed() {
            return sidebar.state === 'collapsed' && !overPage;
        },
        // The sidebar over the page or the docked one, whichever the toggle controls.
        get expanded() {
            return overPage ? sidebar.openMobile : sidebar.open;
        },
        get openOverPage() {
            return sidebar.openMobile;
        },
        setOpenOverPage: sidebar.setOpenMobile,
        toggle: () => (overPage ? sidebar.setOpenMobile(!sidebar.openMobile) : sidebar.setOpen(!sidebar.open)),
    };
}

// A modal pauses the page's shortcuts, and the sidebar over the page is one, so its shortcut belongs to it while it is
// open.
const layer = () => document.querySelector('[data-halogen-sidebar][data-mobile=true]') ?? document.body;

export function useSidebarShortcut() {
    const shell = useShellSidebar();
    onMount(() => shortcuts.register(SIDEBAR_KEYS, shell.toggle, { layer, when: () => shell.hasToggle }));
}
