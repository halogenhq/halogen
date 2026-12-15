import { usePage } from '@inertiajs/react';
import { useSidebar } from '@/components/ui/sidebar';
import { useIsBelow } from '@/hooks/use-breakpoint';

// The registry's sidebar switches at its own `md` alone, and the panel's at its `sidebar.breakpoint`, so the shell
// decides here, and keeps the open state of the sidebar over the page in the primitive's `openMobile`, which its own
// sheet uses below `md`.
export function useShellSidebar() {
    const { panel } = usePage().props;
    const sidebar = useSidebar();
    const overPage = useIsBelow(panel.sidebar?.breakpoint ?? 'lg') || sidebar.isMobile;
    return {
        overPage,
        // Docked and collapsed to its icons or out of the page.
        collapsed: sidebar.state === 'collapsed' && !overPage,
        // The sidebar over the page or the docked one, whichever the toggle controls.
        expanded: overPage ? sidebar.openMobile : sidebar.open,
        openOverPage: sidebar.openMobile,
        setOpenOverPage: sidebar.setOpenMobile,
        toggle: () => (overPage ? sidebar.setOpenMobile(!sidebar.openMobile) : sidebar.setOpen(!sidebar.open)),
    };
}
