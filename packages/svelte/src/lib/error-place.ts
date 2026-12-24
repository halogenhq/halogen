import { matches, navigationItems, type Panel } from '@halogenhq/core';

// The sidebar's item that the page's URL sits under, such as Posts.
export function parentItem(panel: Panel | undefined) {
    const url = window.location.pathname + window.location.search;
    return navigationItems(panel?.navigation ?? []).find(
        (candidate) => candidate.url !== url && matches(candidate.activePattern, url),
    );
}
