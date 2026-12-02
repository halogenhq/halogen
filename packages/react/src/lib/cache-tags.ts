// A visit flushes only the prefetched response of the URL it lands on, so a write that lands
// elsewhere, such as on the record's edit page, would leave the sidebar's prefetched list stale for
// as long as the prefetch lasts. Prefetched links carry their resource's tag, and every write to a
// resource invalidates it.

/** The cache tag of a resource's pages, which every write to the resource invalidates. */
export function resourceCacheTag(slug: string): string {
    return `halogen:${slug}`;
}

/** The cache tag of a record's pages, which a write to the record alone may invalidate. */
export function recordCacheTag(slug: string, key: string): string {
    return `${resourceCacheTag(slug)}:${key}`;
}

/**
 * The cache tags of a prefetched link: its resource's when the URL, relative or absolute, leads into one of the
 * panel's resources on the origin of `base`, the page's URL.
 */
export function linkCacheTags(panelPath: string, url: string, base: string = window.location.href): string[] {
    const target = new URL(url, base);
    if (target.origin !== new URL(base).origin || !target.pathname.startsWith(`${panelPath}/`)) return [];
    const [slug] = target.pathname.slice(panelPath.length + 1).split('/');
    return slug ? [resourceCacheTag(slug)] : [];
}
