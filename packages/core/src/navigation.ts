import type { Color, NavigationBadge, NavigationGroup, NavigationItem, Panel, SubNavigationItem } from './contract.gen';
import { colorClass } from './color-map';
import type { BreadcrumbItem } from './types';

// In the topbar, the sidebar opens over the page on a small screen alone.
/** @internal */
export type NavigationPlace = 'sidebar' | 'topbar' | 'none';

/** @internal */
export function navigationPlace(panel: Pick<Panel, 'topNavigation' | 'withoutNavigation'>): NavigationPlace {
    if (panel.withoutNavigation) return 'none';
    return panel.topNavigation ? 'topbar' : 'sidebar';
}

// A pattern without a query leaves the page's out, since a list's link carries the one that the user left it with. A
// star that ends a path after a segment's name keeps to that segment: `/admin/media*` misses `/admin/media-library`. A
// slash that ends the page's path says nothing.
/** @internal */
export function matches(pattern: string, url: string): boolean {
    const end = pattern.includes('?') ? /#/ : /[?#]/;
    const segment = !pattern.includes('?') && /[^/*]\*$/.test(pattern);
    const source = (segment ? pattern.slice(0, -1) : pattern)
        .split('*')
        .map((part) => part.replace(/[.+?^${}()|[\]\\]/g, '\\$&'))
        .join('.*');

    const page = (url.split(end, 1)[0] ?? '').replace(/^([^?]+)\/(?=\?|$)/, '$1');
    return new RegExp(`^${source}${segment ? '(?:/.*)?' : ''}$`).test(page);
}

/** @internal */
export function navigationItems(groups: NavigationGroup[] = []): NavigationItem[] {
    return groups.flatMap((group) => group.items.flatMap((item) => [item, ...(item.children ?? [])]));
}

// The one item that is current. Of several that match, such as a list and a link to its create page, the longest pattern
// is the closest to the page.
/** @internal */
export function activeItem(groups: NavigationGroup[] | undefined, url: string): NavigationItem | undefined {
    return navigationItems(groups)
        .filter((item) => matches(item.activePattern, url))
        .reduce<NavigationItem | undefined>(
            (closest, item) => (closest && closest.activePattern.length >= item.activePattern.length ? closest : item),
            undefined,
        );
}

// The statuses in the order they ask for attention. Primary, gray and no colour ask for none.
const URGENCY: Color[] = ['danger', 'warning', 'info', 'success'];

// The badge that asks for attention first, as the rail's one dot stands for a group's counts: a status before a custom
// colour, and either before primary and gray. The first of equals wins.
/** @internal */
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

// Where a link back to the page above leads, in place of the breadcrumbs: the nearest crumb above the page that links
// somewhere, so that a record's own pages lead to the record, past a cluster's. A cluster opens its first member, so from
// one of its members it would open that page or a sibling. Its crumb is the one that every tab sits right under, followed
// by the page itself or by the tab of a member's list.
/** @internal */
export function backCrumb(
    crumbs: readonly BreadcrumbItem[],
    tabs: readonly Pick<SubNavigationItem, 'url'>[] = [],
): BreadcrumbItem | undefined {
    const page = crumbs.length - 1;
    const isTab = (href: string | undefined) => tabs.some((tab) => tab.url === href);
    const isCluster = (href: string, index: number) =>
        tabs.length > 0 &&
        tabs.every((tab) => tab.url.slice(0, tab.url.lastIndexOf('/')) === href) &&
        (index + 1 === page || isTab(crumbs[index + 1].href));

    return crumbs
        .slice(0, page)
        .filter((crumb, index) => crumb.href && !isCluster(crumb.href, index))
        .at(-1);
}

// The record that a page of its own, such as its comments, sits under: the crumb right above the page, which every tab
// is under too, or a crumb that leads nowhere, as of a record without a View page. A cluster's crumb is no tab itself.
/** @internal */
export function recordCrumb(
    crumbs: readonly BreadcrumbItem[],
    tabs: readonly Pick<SubNavigationItem, 'url'>[] = [],
): BreadcrumbItem | undefined {
    const crumb = crumbs.at(-2);
    if (!crumb || crumbs.length < 3 || tabs.length === 0) return undefined;
    const { href } = crumb;
    if (!href) return crumb;
    const isRecord =
        tabs.some((tab) => tab.url === href) && tabs.every(({ url }) => url === href || url.startsWith(`${href}/`));
    return isRecord ? crumb : undefined;
}

// A count is plain text. A status colour tints it, and primary, a badge's colour unless set, and gray keep the place's
// own, so that the primary marks only what is current.
/** @internal */
export function countTone(badge: NavigationBadge, own?: string): string | undefined {
    const { color } = badge;
    return color && color !== 'primary' && color !== 'gray' ? colorClass(color, 'text') : own;
}
