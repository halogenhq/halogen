import { navigationPlace } from '@halogenhq/core';
import { useSidebar } from '@/components/ui/sidebar';
import { usePanel } from '@/lib/panel-context.svelte';
import { useIsBelow } from '@/lib/use-breakpoint.svelte';

// The keys that the registry binds to the docked sidebar, and `useSidebarShortcut` to the one over the page.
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

// The registry's listener on the window toggles the docked sidebar from `md`, whatever used the key before. The shell
// stops the key short of it over the page, which it opens itself, and where a text editor used the key, as for bold.
export function useSidebarShortcut() {
    const shell = useShellSidebar();
    $effect(() => {
        const onKeyDown = (event: KeyboardEvent) => {
            if (event.key !== 'b' || !(event.metaKey || event.ctrlKey)) return;
            if (event.defaultPrevented || shell.overPage) event.stopPropagation();
            if (event.defaultPrevented || !shell.overPage) return;
            event.preventDefault();
            shell.setOpenOverPage(!shell.openOverPage);
        };
        document.addEventListener('keydown', onKeyDown);
        return () => document.removeEventListener('keydown', onKeyDown);
    });
}
