import { describe, expect, it } from 'vitest';
import { filterTenants, isTenantSearchable } from './tenant-menu';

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
});
