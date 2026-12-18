import type { Color, NavigationBadge, NavigationGroup, NavigationItem, Panel } from './contract.gen';

// In the topbar, the sidebar opens over the page on a small screen alone.
export type NavigationPlace = 'sidebar' | 'topbar' | 'none';

export function navigationPlace(panel: Pick<Panel, 'topNavigation' | 'withoutNavigation'>): NavigationPlace {
    if (panel.withoutNavigation) return 'none';
    return panel.topNavigation ? 'topbar' : 'sidebar';
}

// A pattern without a query leaves the page's out, since a list's link carries the one that the user left it with. A
// star that ends a path after a segment's name keeps to that segment: `/admin/media*` misses `/admin/media-library`.
export function matches(pattern: string, url: string): boolean {
    const end = pattern.includes('?') ? /#/ : /[?#]/;
    const segment = !pattern.includes('?') && /[^/*]\*$/.test(pattern);
    const source = (segment ? pattern.slice(0, -1) : pattern)
        .split('*')
        .map((part) => part.replace(/[.+?^${}()|[\]\\]/g, '\\$&'))
        .join('.*');

    return new RegExp(`^${source}${segment ? '(?:/.*)?' : ''}$`).test(url.split(end, 1)[0] ?? '');
}

// A navigation that hides the children shows their activity on the item.
export function hasActiveChild(item: NavigationItem, url: string): boolean {
    return (item.children ?? []).some((child) => matches(child.activePattern, url));
}

export function navigationItems(groups: NavigationGroup[]): NavigationItem[] {
    return groups.flatMap((group) => group.items.flatMap((item) => [item, ...(item.children ?? [])]));
}

// The statuses in the order they ask for attention. Primary, gray and no colour ask for none.
const URGENCY: Color[] = ['danger', 'warning', 'info', 'success'];

// The badge that asks for attention first, as the rail's one dot stands for a group's counts: a status before a custom
// colour, and either before primary and gray. The first of equals wins.
export function mostUrgentBadge(badges: NavigationBadge[]): NavigationBadge | undefined {
    const rank = ({ color }: NavigationBadge) => {
        if (!color || color === 'primary' || color === 'gray') return URGENCY.length + 1;
        const index = URGENCY.indexOf(color);
        return index === -1 ? URGENCY.length : index;
    };
    return badges.reduce<NavigationBadge | undefined>(
        (first, badge) => (first && rank(first) <= rank(badge) ? first : badge),
        undefined,
    );
}
