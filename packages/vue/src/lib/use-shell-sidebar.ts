import { navigationPlace } from '@halogenhq/core';
import { computed, watchPostEffect } from 'vue';
import { useSidebar } from '@/components/ui/sidebar';
import { usePanel } from '@/lib/panel-context';
import { useIsBelow } from '@/lib/use-breakpoint';

// The keys that the registry binds to the docked sidebar, and `useSidebarShortcut` to the one over the page.
export const SIDEBAR_KEYS = 'mod+b';

// The registry's sidebar switches at its own `md` alone, and the panel's at its `sidebar.breakpoint`, so the shell
// decides here, and keeps the open state of the sidebar over the page in the primitive's `openMobile`, which its own
// sheet uses below `md`.
export function useShellSidebar() {
    const panel = usePanel();
    const sidebar = useSidebar();
    const isBelow = useIsBelow(() => panel.value.sidebar?.breakpoint ?? 'lg');
    const overPage = computed(() => isBelow.value || sidebar.isMobile.value);
    return {
        overPage,
        // A sidebar that never collapses has its toggle only where it opens over the page, as a panel with its navigation
        // in the topbar does.
        hasToggle: computed(() => {
            const place = navigationPlace(panel.value);
            return place === 'sidebar'
                ? overPage.value || panel.value.sidebar?.collapsible !== 'none'
                : place === 'topbar' && overPage.value;
        }),
        // Docked and collapsed to its icons or out of the page.
        collapsed: computed(() => sidebar.state.value === 'collapsed' && !overPage.value),
        // The sidebar over the page or the docked one, whichever the toggle controls.
        expanded: computed(() => (overPage.value ? sidebar.openMobile.value : sidebar.open.value)),
        openOverPage: sidebar.openMobile,
        setOpenOverPage: sidebar.setOpenMobile,
        toggle: () =>
            overPage.value ? sidebar.setOpenMobile(!sidebar.openMobile.value) : sidebar.setOpen(!sidebar.open.value),
    };
}

// The registry's listener on the window toggles the docked sidebar from `md`, whatever used the key before. The shell
// stops the key short of it over the page, which it opens itself, and where a text editor used the key, as for bold.
export function useSidebarShortcut() {
    const { overPage, openOverPage, setOpenOverPage } = useShellSidebar();
    watchPostEffect((onCleanup) => {
        const onKeyDown = (event: KeyboardEvent) => {
            if (event.key !== 'b' || !(event.metaKey || event.ctrlKey)) return;
            if (event.defaultPrevented || overPage.value) event.stopPropagation();
            if (event.defaultPrevented || !overPage.value) return;
            event.preventDefault();
            setOpenOverPage(!openOverPage.value);
        };
        document.addEventListener('keydown', onKeyDown);
        onCleanup(() => document.removeEventListener('keydown', onKeyDown));
    });
}
