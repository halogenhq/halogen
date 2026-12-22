import { useEffect } from 'react';
import { useSidebar } from '@/components/ui/sidebar';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { usePanel } from '@/lib/panel-context';

// The registry's sidebar switches at its own `md` alone, and the panel's at its `sidebar.breakpoint`, so the shell
// decides here, and keeps the open state of the sidebar over the page in the primitive's `openMobile`, which its own
// sheet uses below `md`.
export function useShellSidebar() {
    const panel = usePanel();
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

// The registry's shortcut toggles the docked sidebar from `md`, so over the page the shell takes the key before it
// reaches the registry's listener on the window. A text editor that has already used it, as for bold, keeps it.
export function useShortcutOverPage() {
    const { overPage, openOverPage, setOpenOverPage } = useShellSidebar();
    useEffect(() => {
        if (!overPage) return;
        const onKeyDown = (event: KeyboardEvent) => {
            if (event.key !== 'b' || !(event.metaKey || event.ctrlKey)) return;
            event.stopPropagation();
            if (event.defaultPrevented) return;
            event.preventDefault();
            setOpenOverPage(!openOverPage);
        };
        document.addEventListener('keydown', onKeyDown);
        return () => document.removeEventListener('keydown', onKeyDown);
    }, [overPage, openOverPage, setOpenOverPage]);
}
