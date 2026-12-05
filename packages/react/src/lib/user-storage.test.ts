import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { forgetUserStorage, readStorage, userStorageKey, writeStorage } from '@/lib/user-storage';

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

    it("keys a page's state by the user, so that the next user of the browser reads none of it", () => {
        writeStorage(userStorageKey('list', 7, '/admin/subscribers'), 'search=ada%40example.com');
        expect(readStorage(userStorageKey('list', 7, '/admin/subscribers'))).toBe('search=ada%40example.com');
        expect(readStorage(userStorageKey('list', 8, '/admin/subscribers'))).toBeNull();
        expect(userStorageKey('layout', undefined, '/admin/posts')).toBe('halogen:layout:guest:/admin/posts');
    });

    it("forgets everything under halogen: on a logout, but the browser's own preferences", () => {
        stored.set('halogen:list:7:/admin/posts', 'search=rust');
        stored.set('halogen:recent-records', '[]');
        stored.set('halogen:single-key-shortcuts', 'off');
        stored.set('theme', 'dark');
        forgetUserStorage();
        expect([...stored.keys()]).toEqual(['halogen:single-key-shortcuts', 'theme']);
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
        expect(readStorage('halogen:list:7:/admin/posts')).toBeNull();
        expect(() => writeStorage('halogen:list:7:/admin/posts', 'page=2')).not.toThrow();
        expect(() => forgetUserStorage()).not.toThrow();
    });
});
