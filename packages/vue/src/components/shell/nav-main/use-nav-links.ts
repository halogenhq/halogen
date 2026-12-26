import {
    activeItem,
    isWriting,
    keepSame,
    matches,
    yieldToWrites,
    type Icon as IconName,
    type NavigationBadge,
    type NavigationGroup,
    type NavigationItem,
} from '@halogenhq/core';
import { router, usePage } from '@inertiajs/vue3';
import { computed, shallowRef, watch, watchPostEffect, type ComputedRef, type Ref } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { usePendingPage } from '@/lib/use-pending-page';
import { useIsWriting } from '@/lib/writes';

// As data, whose object stays the same while it reads the same, so that an item draws only when what it shows changes.
export type NavLink = {
    url: string;
    label: string;
    icon?: IconName;
    isDashboard?: boolean;
    active: boolean;
    childActive: boolean;
    badge?: NavigationBadge;
    newTab?: boolean;
    children: NavLink[];
};

type Links = {
    // Of the items without a group, after the Dashboard's, which leads them unless the panel's home is elsewhere.
    ungrouped: NavLink[];
    grouped: { group: NavigationGroup; links: NavLink[] }[];
};

// The badges load after each page, so the navigation keeps the previous page's until they come. They count what a write
// in flight changes, so they load after it.
function useBadges(): Readonly<Ref<Record<string, NavigationBadge>>> {
    const page = usePage();
    const panel = usePanel();
    const writing = useIsWriting();
    const last = shallowRef(page.props.navigationBadges ?? {});
    watch(
        () => page.props.navigationBadges,
        (loaded) => {
            if (loaded) last.value = loaded;
        },
    );
    let fetching = false;
    watchPostEffect(() => {
        // Each page asks anew.
        void page.url;
        if (!panel.value.hasNavigationBadges || page.props.navigationBadges) return;
        if (writing.value || isWriting() || fetching) return;
        fetching = true;
        router.reload(
            yieldToWrites({
                only: ['navigationBadges'],
                preserveErrors: true,
                onFinish: () => (fetching = false),
            }),
        );
    });
    return last;
}

// The item of the page that a visit is on its way to is current from the click.
export function useNavLinks(): { url: ComputedRef<string>; links: ComputedRef<Links> } {
    const page = usePage();
    const pending = usePendingPage();
    const panel = usePanel();
    const badges = useBadges();
    const t = useTranslator();
    const url = computed(() => pending.value ?? page.url);
    const kept = new Map<string, NavLink>();

    const keep = (link: NavLink): NavLink => {
        const same = keepSame(kept.get(link.url), link);
        kept.set(link.url, same);
        return same;
    };
    const current = computed(() => activeItem(panel.value.navigation ?? [], url.value));
    const link = (item: NavigationItem): NavLink => {
        const active = item === current.value;
        return keep({
            url: item.url,
            label: item.label,
            icon: (active && item.activeIcon) || item.icon,
            active,
            childActive: (item.children ?? []).some((child) => child === current.value),
            badge: badges.value[item.url],
            newTab: item.openUrlInNewTab,
            children: (item.children ?? []).map(link),
        });
    };
    const home = (): NavLink[] => {
        if (panel.value.homeUrl) return [];
        // A panel at its host's root has an empty path.
        const root = panel.value.path || '/';
        return [
            keep({
                url: root,
                label: panel.value.homeLabel ?? t('pages.dashboard.title'),
                isDashboard: true,
                active: matches(root, url.value),
                childActive: false,
                children: [],
            }),
        ];
    };
    const links = computed(() => {
        const groups = panel.value.navigation ?? [];
        return {
            ungrouped: [...home(), ...groups.filter((group) => !group.label).flatMap((group) => group.items.map(link))],
            grouped: groups.filter((group) => group.label).map((group) => ({ group, links: group.items.map(link) })),
        };
    });
    return { url, links };
}
