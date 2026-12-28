import { pageAddress } from './url';

// A visit flushes only the prefetched response of the URL it lands on, so a write that lands
// elsewhere, such as on the record's edit page, would leave the sidebar's prefetched list stale for
// as long as the prefetch lasts. Prefetched links carry their resource's tag, and every write to a
// resource invalidates it.

// Every write to the resource invalidates it.
/** @internal */
export function resourceCacheTag(slug: string): string {
    return `halogen:${slug}`;
}

// For a write to the record alone.
/** @internal */
export function recordCacheTag(slug: string, key: string): string {
    return `${resourceCacheTag(slug)}:${key}`;
}

// A prefetched link's: its resource's, when the URL leads into one of the panel's resources on the origin of `base`.
/** @internal */
export function linkCacheTags(panelPath: string, url: string, base: string = pageAddress()): string[] {
    const target = new URL(url, base);
    if (target.origin !== new URL(base).origin || !target.pathname.startsWith(`${panelPath}/`)) return [];
    const [slug] = target.pathname.slice(panelPath.length + 1).split('/');
    return slug ? [resourceCacheTag(slug)] : [];
}
