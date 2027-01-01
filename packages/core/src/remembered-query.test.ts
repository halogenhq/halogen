// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
    arrivalQuery,
    rememberedQuery,
    rememberedUrl,
    rememberQuery,
    subscribeToRememberedQueries,
    filtersQuery,
} from './remembered-query';
import type { StorageOwner } from './user-storage';

describe('remembered queries', () => {
    const under = (tenant: string): StorageOwner => ({
        auth: { user: { id: 7 } },
        panel: { tenant: { url: `/admin/${tenant}` } },
    });
    const forge = under('forge');

    beforeEach(() => {
        const stored = new Map<string, string>();
        vi.stubGlobal('localStorage', {
            getItem: (key: string) => stored.get(key) ?? null,
            setItem: (key: string, value: string) => void stored.set(key, value),
            removeItem: (key: string) => void stored.delete(key),
        });
    });
    afterEach(() => vi.unstubAllGlobals());

    it('open a list and a dashboard as the user left them', () => {
        rememberQuery('list', forge, '/admin/forge/posts', 'search=rust');
        rememberQuery('dashboard', forge, '/admin/forge', 'filters%5Brange%5D=30');
        expect(rememberedUrl(forge, '/admin/forge/posts')).toBe('/admin/forge/posts?search=rust');
        expect(rememberedUrl(forge, `${window.location.origin}/admin/forge/posts`)).toBe(
            `${window.location.origin}/admin/forge/posts?search=rust`,
        );
        expect(rememberedUrl(forge, '/admin/forge')).toBe('/admin/forge?filters%5Brange%5D=30');
    });

    it('leave alone the links that name a query, another page or another site', () => {
        rememberQuery('list', forge, '/admin/forge/posts', 'search=rust');
        for (const url of [
            '/admin/forge/posts?tab=drafts',
            '/admin/forge/posts#latest',
            '/admin/forge/posts/7/edit',
            '/admin/forge/tags',
            'https://example.com/admin/forge/posts',
        ])
            expect(rememberedUrl(forge, url)).toBe(url);
    });

    it('are none of a page whose query the user cleared, of another user or under another tenant', () => {
        rememberQuery('list', forge, '/admin/forge/posts', 'search=rust');
        const other = { ...forge, auth: { user: { id: 8 } } };
        expect(rememberedUrl(other, '/admin/forge/posts')).toBe('/admin/forge/posts');
        // Tenants that each have a domain share their paths.
        expect(rememberedUrl(under('anvil'), '/admin/forge/posts')).toBe('/admin/forge/posts');
        rememberQuery('list', forge, '/admin/forge/posts', '');
        expect(rememberedQuery('list', forge, '/admin/forge/posts')).toBe('');
        expect(rememberedUrl(forge, '/admin/forge/posts')).toBe('/admin/forge/posts');
    });

    it('tell their readers of a change in this tab and in another', () => {
        const changed = vi.fn();
        const unsubscribe = subscribeToRememberedQueries(changed);
        rememberQuery('list', forge, '/admin/forge/posts', 'search=rust');
        expect(changed).toHaveBeenCalledTimes(1);
        window.dispatchEvent(new StorageEvent('storage'));
        expect(changed).toHaveBeenCalledTimes(2);
        unsubscribe();
        rememberQuery('list', forge, '/admin/forge/posts', '');
        window.dispatchEvent(new StorageEvent('storage'));
        expect(changed).toHaveBeenCalledTimes(2);
    });

    it('bring a redirect to the bare list back to them, but not an address that the browser loads', () => {
        const arrived = { loaded: false, hasDefaultView: false };
        expect(arrivalQuery('', 'search=rust', arrived)).toBe('search=rust');
        expect(arrivalQuery('', 'search=rust', { ...arrived, loaded: true })).toBeUndefined();
        expect(arrivalQuery('', '', arrived)).toBeUndefined();
        expect(arrivalQuery('search=rust', 'search=rust', arrived)).toBeUndefined();
        expect(arrivalQuery('tab=drafts', 'search=rust', arrived)).toBeUndefined();
    });

    it('give way to a default view that another browser saved', () => {
        const arrived = { loaded: false, hasDefaultView: true };
        expect(arrivalQuery('search=rust', 'search=rust', arrived)).toBe('');
        expect(arrivalQuery('tab=drafts', 'search=rust', arrived)).toBeUndefined();
        expect(arrivalQuery('tab=drafts', '', arrived)).toBeUndefined();
        expect(arrivalQuery('search=rust', 'search=rust', { ...arrived, loaded: true })).toBeUndefined();
    });
});

it("keeps a dashboard's filters of the query, and nothing else", () => {
    expect(filtersQuery('?filters[from]=2026-12-01&page=2&filters[author]=3')).toBe(
        'filters%5Bfrom%5D=2026-12-01&filters%5Bauthor%5D=3',
    );
    expect(filtersQuery('?page=2')).toBe('');
});
