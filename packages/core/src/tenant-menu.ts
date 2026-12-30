/** @module @internal */

import type { TenantItem } from './contract.gen';
import { foldSearch } from './search-fold';

// Beyond it, the menu offers a search field.
const TENANT_SEARCH_THRESHOLD = 10;

export function isTenantSearchable(tenants: readonly TenantItem[]): boolean {
    return tenants.length >= TENANT_SEARCH_THRESHOLD;
}

// Whatever the case, accents and spaces.
export function filterTenants(tenants: readonly TenantItem[], search: string): TenantItem[] {
    const wanted = normalize(search);
    return wanted === '' ? [...tenants] : tenants.filter((tenant) => normalize(tenant.name).includes(wanted));
}

// Another tenant's host is one with a tenant domain: the menu leads there with a full page load, since a visit's
// request can't cross origins.
export function isOtherOrigin(url: string, base: string): boolean {
    return new URL(url, base).origin !== new URL(base).origin;
}

function normalize(text: string): string {
    return foldSearch(text).replace(/\p{White_Space}+/gu, '');
}
