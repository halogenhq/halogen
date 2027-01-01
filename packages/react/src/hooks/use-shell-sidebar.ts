import { navigationPlace } from '@halogenhq/core';
import { shortcuts } from '@ui-sdk/react/shortcuts';
import { useEffect, useRef } from 'react';
import { useSidebar } from '@/components/ui/sidebar';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { usePanel } from '@/lib/panel-context';

export const SIDEBAR_KEYS = 'mod+b';

// The registry's sidebar switches at its own `md` alone, and the panel's at its `sidebar.breakpoint`, so the shell
// decides here, and keeps the open state of the sidebar over the page in the primitive's `openMobile`, which its own
// sheet uses below `md`.
export function useShellSidebar() {
    const panel = usePanel();
    const sidebar = useSidebar();
    const overPage = useIsBelow(panel.sidebar?.breakpoint ?? 'lg') || sidebar.isMobile;
    const place = navigationPlace(panel);
    return {
        overPage,
        // A sidebar that never collapses has its toggle only where it opens over the page, as a panel with its navigation
        // in the topbar does.
        hasToggle:
            place === 'sidebar' ? overPage || panel.sidebar?.collapsible !== 'none' : place === 'topbar' && overPage,
        // Docked and collapsed to its icons or out of the page.
        collapsed: sidebar.state === 'collapsed' && !overPage,
        // The sidebar over the page or the docked one, whichever the toggle controls.
        expanded: overPage ? sidebar.openMobile : sidebar.open,
        openOverPage: sidebar.openMobile,
        setOpenOverPage: sidebar.setOpenMobile,
        toggle: () => (overPage ? sidebar.setOpenMobile(!sidebar.openMobile) : sidebar.setOpen(!sidebar.open)),
    };
}

// A modal pauses the page's shortcuts, and the sidebar over the page is one, so its shortcut belongs to it while it is
// open.
const layer = () => document.querySelector('[data-halogen-sidebar][data-mobile=true]') ?? document.body;

export function useSidebarShortcut() {
    const shell = useShellSidebar();
    // Not an effect event, since the sheet of the shortcuts asks `when` as it renders.
    const latest = useRef(shell);
    useEffect(() => {
        latest.current = shell;
    });
    useEffect(
        () =>
            shortcuts.register(SIDEBAR_KEYS, () => latest.current.toggle(), {
                layer,
                when: () => latest.current.hasToggle,
            }),
        [],
    );
}
