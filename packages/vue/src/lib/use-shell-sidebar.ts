import { navigationPlace } from '@halogenhq/core';
import { shortcuts } from '@ui-sdk/vue/shortcuts';
import { computed, onBeforeUnmount, onMounted } from 'vue';
import { useSidebar } from '@/components/ui/sidebar';
import { usePanel } from '@/lib/panel-context';
import { useIsBelow } from '@/lib/use-breakpoint';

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

// A modal pauses the page's shortcuts, and the sidebar over the page is one, so its shortcut belongs to it while it is
// open.
const layer = () => document.querySelector('[data-halogen-sidebar][data-mobile=true]') ?? document.body;

export function useSidebarShortcut() {
    const { hasToggle, toggle } = useShellSidebar();
    let unregister: (() => void) | undefined;
    onMounted(() => (unregister = shortcuts.register(SIDEBAR_KEYS, toggle, { layer, when: () => hasToggle.value })));
    onBeforeUnmount(() => unregister?.());
}
