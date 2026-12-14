import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { forgetUserStorage, readJson, SINGLE_KEYS, userStorageKey, writeJson } from './user-storage';

describe('the storage of the user at the browser', () => {
    let stored: Map<string, string>;
    beforeEach(() => {
        stored = new Map();
        vi.stubGlobal('localStorage', {
            get length() {
                return stored.size;
            },
            key: (index: number) => [...stored.keys()][index] ?? null,
            getItem: (key: string) => stored.get(key) ?? null,
            setItem: (key: string, value: string) => void stored.set(key, value),
            removeItem: (key: string) => void stored.delete(key),
        });
    });
    afterEach(() => vi.unstubAllGlobals());

    it('round-trips JSON and ignores malformed or missing data', () => {
        const key = 'halogen:recent-records';
        expect(readJson(key)).toBeNull();
        stored.set(key, '{');
        expect(readJson(key)).toBeNull();
        writeJson(key, { records: [] });
        expect(readJson<{ records: string[] }>(key)).toEqual({ records: [] });
        writeJson(key, '7');
        expect(readJson<string>(key)).toBe('7');
    });

    it('keeps text identifiers and flags in their stored form', () => {
        stored.set('seen', '9007199254740993');
        expect(readJson('seen', 'text')).toBe('9007199254740993');
        writeJson(SINGLE_KEYS, 'off', 'text');
        expect(stored.get('halogen:single-key-shortcuts')).toBe('off');
    });

    it("keys a page's state by the user, so that the next user of the browser reads none of it", () => {
        const [ada, grace] = [{ auth: { user: { id: 7 } } }, { auth: { user: { id: 8 } } }];
        writeJson(userStorageKey('list', ada, '/admin/subscribers'), 'search=ada%40example.com', 'text');
        expect(readJson(userStorageKey('list', ada, '/admin/subscribers'), 'text')).toBe('search=ada%40example.com');
        expect(readJson(userStorageKey('list', grace, '/admin/subscribers'), 'text')).toBeNull();
        expect(userStorageKey('layout', { auth: { user: null } }, '/admin/posts')).toBe(
            'halogen:layout:guest:/admin/posts',
        );
    });

    it("keys it by the tenant too, so that switching tenants never brings the other tenant's last search", () => {
        const under = (url: string) => ({ auth: { user: { id: 7 } }, panel: { tenant: { url } } });
        const [forge, anvil] = [under('https://example.com/admin/forge'), under('https://example.com/admin/anvil')];
        writeJson(userStorageKey('list', forge, '/admin/posts'), 'search=rust', 'text');
        expect(readJson(userStorageKey('list', forge, '/admin/posts'), 'text')).toBe('search=rust');
        expect(readJson(userStorageKey('list', anvil, '/admin/posts'), 'text')).toBeNull();
        expect(userStorageKey('list', forge, '/admin/posts')).toBe(
            'halogen:list:7@https://example.com/admin/forge:/admin/posts',
        );
    });

    it("forgets everything under halogen: on a logout, but the browser's own preferences", () => {
        stored.set('halogen:list:7:/admin/posts', 'search=rust');
        stored.set('halogen:recent-records', '[]');
        stored.set(SINGLE_KEYS, 'off');
        stored.set('theme', 'dark');
        forgetUserStorage();
        expect([...stored.keys()]).toEqual([SINGLE_KEYS, 'theme']);
    });

    it('reads and writes nothing when storage refuses, as in a private window', () => {
        vi.stubGlobal('localStorage', {
            getItem: () => {
                throw new Error('denied');
            },
            setItem: () => {
                throw new Error('denied');
            },
        });
        expect(readJson('halogen:list:7:/admin/posts', 'text')).toBeNull();
        expect(() => writeJson('halogen:list:7:/admin/posts', 'page=2', 'text')).not.toThrow();
        expect(readJson('halogen:recent-records')).toBeNull();
        expect(() => writeJson('halogen:recent-records', { records: [] })).not.toThrow();
        expect(() => forgetUserStorage()).not.toThrow();
    });
});
