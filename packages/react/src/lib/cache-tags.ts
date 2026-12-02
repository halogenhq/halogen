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

/** The cache tags of a prefetched link: its resource's when the URL leads into one of the panel's resources. */
export function linkCacheTags(panelPath: string, url: string): string[] {
    if (!url.startsWith(`${panelPath}/`)) return [];
    const [slug] = url.slice(panelPath.length + 1).split(/[/?#]/);
    return slug ? [resourceCacheTag(slug)] : [];
}
