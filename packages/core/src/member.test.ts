import { describe, expect, it } from 'vitest';
import type { SharedProps } from './contract.gen';
import { isMember } from './member';

const member = (panel: Partial<SharedProps['panel']>, user: object | null = { id: 1, name: 'Ada' }) =>
    isMember({ auth: { user }, panel } as unknown as SharedProps);

describe('isMember', () => {
    it('counts a user that the panel lets in, with an empty menu or none too', () => {
        expect(member({ navigation: [] })).toBe(true);
        expect(member({ creatableResources: [] })).toBe(true);
        expect(member({ navigation: [], tenant: { name: 'The Forge' } as never })).toBe(true);
    });

    it('leaves out a user that the panel refuses, whose page has no menu', () => {
        expect(member({})).toBe(false);
        expect(isMember({ auth: { user: { id: 1, name: 'Ada' } } as never })).toBe(false);
    });

    it('leaves out a user outside a tenant', () => {
        expect(member({ navigation: [], creatableResources: [], tenant: null })).toBe(false);
    });

    it('leaves out a guest, whose menu a panel that guests read sends', () => {
        expect(member({ navigation: [] }, null)).toBe(false);
        expect(isMember({})).toBe(false);
    });
});
