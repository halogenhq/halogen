import type { TenantItem } from './contract.gen';
import { foldSearch } from './search-fold';

/** How many tenants the tenant menu lists before it offers a search field over them, as Filament's does. */
export const TENANT_SEARCH_THRESHOLD = 10;

/** Whether the tenant menu offers a search field over `tenants`. */
export function isTenantSearchable(tenants: readonly TenantItem[]): boolean {
    return tenants.length >= TENANT_SEARCH_THRESHOLD;
}

/** The tenants whose names hold `search`, as Filament's tenant menu matches them: whatever the case, accents and spaces. */
export function filterTenants(tenants: readonly TenantItem[], search: string): TenantItem[] {
    const wanted = normalize(search);
    return wanted === '' ? [...tenants] : tenants.filter((tenant) => normalize(tenant.name).includes(wanted));
}

/**
 * Whether `url` is on another origin than the page at `base`, as another tenant's host is with a tenant domain: the
 * menu leads there with a full page load, since a visit's request can't cross origins.
 */
export function isOtherOrigin(url: string, base: string): boolean {
    return new URL(url, base).origin !== new URL(base).origin;
}

function normalize(text: string): string {
    return foldSearch(text).replace(/\p{White_Space}+/gu, '');
}
