import { describe, expect, it } from 'vitest';
import { filterTenants, isOtherOrigin, isTenantSearchable } from './tenant-menu';

const tenant = (name: string) => ({ name, url: `https://example.com/admin/${name.toLowerCase()}` });

describe('the tenant menu', () => {
    it('offers a search field from ten tenants on, as Filament does', () => {
        const tenants = Array.from({ length: 10 }, (_, index) => tenant(`Title ${index}`));
        expect(isTenantSearchable(tenants.slice(0, 9))).toBe(false);
        expect(isTenantSearchable(tenants)).toBe(true);
    });

    it('matches a name whatever its case, accents and spaces', () => {
        const tenants = [tenant('The Anvil'), tenant('Tạp chí Rèn'), tenant('The Forge')];
        expect(filterTenants(tenants, 'theanvil').map((t) => t.name)).toEqual(['The Anvil']);
        expect(filterTenants(tenants, 'tap CHI').map((t) => t.name)).toEqual(['Tạp chí Rèn']);
        expect(filterTenants(tenants, '  ')).toHaveLength(3);
        expect(filterTenants(tenants, 'nothing')).toEqual([]);
    });

    it("tells another tenant's host from the page's own origin", () => {
        const page = 'https://forge.example.com/admin/posts';
        expect(isOtherOrigin('https://anvil.example.com/admin/posts', page)).toBe(true);
        expect(isOtherOrigin('https://example.com/admin/new', page)).toBe(true);
        expect(isOtherOrigin('https://forge.example.com/admin/profile', page)).toBe(false);
        expect(isOtherOrigin('/admin/anvil/posts', page)).toBe(false);
    });
});
