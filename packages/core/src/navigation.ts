import type { NavigationGroup, NavigationItem, Panel } from './contract.gen';

/**
 * Where the panel's navigation shows: in the sidebar, in the topbar with the sidebar opening over the page only on a
 * small screen, or nowhere.
 */
export type NavigationPlace = 'sidebar' | 'topbar' | 'none';

/** Where `panel` shows its navigation. */
export function navigationPlace(panel: Pick<Panel, 'topNavigation' | 'withoutNavigation'>): NavigationPlace {
    if (panel.withoutNavigation) return 'none';
    return panel.topNavigation ? 'topbar' : 'sidebar';
}

/** Whether `url` matches an item's `activePattern`, in which `*` matches any run of characters. */
export function matches(pattern: string, url: string): boolean {
    const source = pattern
        .split('*')
        .map((part) => part.replace(/[.+?^${}()|[\]\\]/g, '\\$&'))
        .join('.*');

    return new RegExp(`^${source}$`).test(url);
}

/** Whether one of `item`'s children is active at `url`, which a navigation that hides the children shows on the item. */
export function hasActiveChild(item: NavigationItem, url: string): boolean {
    return (item.children ?? []).some((child) => matches(child.activePattern, url));
}

/** Every item of the navigation's groups, in order, each parent's children after it. */
export function navigationItems(groups: NavigationGroup[]): NavigationItem[] {
    return groups.flatMap((group) => group.items.flatMap((item) => [item, ...(item.children ?? [])]));
}
