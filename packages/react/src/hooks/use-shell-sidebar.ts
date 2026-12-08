import { usePage } from '@inertiajs/react';
import { useIsBelow } from '@/components/patterns/use-breakpoint';
import { useSidebar } from '@/components/ui/sidebar';

/**
 * How the panel's sidebar shows at the window's width. Below the panel's `sidebar.breakpoint`, `lg` unless set (D45),
 * it opens over the page from its toggle, whatever its `collapsible` says, and from there up it docks beside the page.
 * The registry's sidebar switches at its own `md` alone, so the shell decides here, through the theme's
 * `--breakpoint-*` (`useIsBelow`), and keeps the open state of the sidebar over the page in the primitive's
 * `openMobile`, which its own sheet uses below `md`.
 */
export function useShellSidebar() {
    const { panel } = usePage().props;
    const sidebar = useSidebar();
    const overPage = useIsBelow(panel.sidebar?.breakpoint ?? 'lg') || sidebar.isMobile;
    return {
        overPage,
        /** Docked and collapsed to its icons or out of the page. */
        collapsed: sidebar.state === 'collapsed' && !overPage,
        /** Whether what the toggle controls, the sidebar over the page or the docked one, is open. */
        expanded: overPage ? sidebar.openMobile : sidebar.open,
        openOverPage: sidebar.openMobile,
        setOpenOverPage: sidebar.setOpenMobile,
        toggle: () => (overPage ? sidebar.setOpenMobile(!sidebar.openMobile) : sidebar.setOpen(!sidebar.open)),
    };
}
