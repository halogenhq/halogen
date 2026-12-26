import {
    activeItem,
    isWriting,
    matches,
    yieldToWrites,
    type Icon,
    type NavigationBadge,
    type NavigationItem,
} from '@halogenhq/core';
import { router, usePage } from '@inertiajs/svelte';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context.svelte';
import { usePendingPage } from '@/lib/use-pending-page.svelte';
import type { Current } from '@/lib/use-snapshot.svelte';
import { useIsWriting } from '@/lib/writes';

export type NavLink = {
    url: string;
    label: string;
    icon?: Icon;
    isDashboard?: boolean;
    active: boolean;
    childActive: boolean;
    badge?: NavigationBadge;
    newTab?: boolean;
    children: NavLink[];
};

// The badges load after each page, so the navigation keeps the previous page's until they come. They count what a write
// in flight changes, so they load after it.
function useBadges(): Current<Record<string, NavigationBadge>> {
    const page = usePage();
    const panel = usePanel();
    const writing = useIsWriting();
    let last: Record<string, NavigationBadge> = {};
    const badges = $derived((last = page.props.navigationBadges ?? last));
    let fetching = false;
    $effect(() => {
        void page.url;
        const isWanted = panel.current.hasNavigationBadges === true && !page.props.navigationBadges;
        if (!isWanted || writing.current || isWriting() || fetching) return;
        fetching = true;
        router.reload(
            yieldToWrites({
                only: ['navigationBadges'],
                preserveErrors: true,
                onFinish: () => (fetching = false),
            }),
        );
    });
    return {
        get current() {
            return badges;
        },
    };
}

// `home` is the Dashboard's link, which leads the items without a group unless the panel's home is elsewhere. The item of
// the page that a visit is on its way to is current from the click.
export function useNavLinks() {
    const page = usePage();
    const pending = usePendingPage();
    const panel = usePanel();
    const badges = useBadges();
    const t = useTranslator();
    const url = $derived(pending.current ?? page.url);
    // A panel at its host's root has an empty path.
    const root = $derived(panel.current.path || '/');
    const groups = $derived(panel.current.navigation ?? []);

    const current = $derived(activeItem(groups, url));

    const link = (item: NavigationItem): NavLink => {
        const active = item === current;
        return {
            url: item.url,
            label: item.label,
            icon: (active && item.activeIcon) || item.icon,
            active,
            childActive: (item.children ?? []).some((child) => child === current),
            badge: badges.current[item.url],
            newTab: item.openUrlInNewTab,
            children: (item.children ?? []).map(link),
        };
    };

    return {
        get url() {
            return url;
        },
        get current() {
            return current;
        },
        get path() {
            return panel.current.path;
        },
        link,
        get home(): NavLink[] {
            if (panel.current.homeUrl) return [];
            return [
                {
                    url: root,
                    label: panel.current.homeLabel ?? t('pages.dashboard.title'),
                    isDashboard: true,
                    active: matches(root, url),
                    childActive: false,
                    children: [],
                },
            ];
        },
        get ungrouped() {
            return groups.filter((group) => !group.label);
        },
        get grouped() {
            return groups.filter((group) => group.label);
        },
    };
}
