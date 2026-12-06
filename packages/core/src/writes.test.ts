// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { afterWrites, isWriting } from './writes';

function fire(name: 'start' | 'finish', method: string) {
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
}

describe('isWriting', () => {
    it('holds while a visit that writes is in flight, and ignores reads', () => {
        expect(isWriting()).toBe(false);
        fire('start', 'get');
        expect(isWriting()).toBe(false);
        fire('start', 'patch');
        fire('start', 'post');
        fire('finish', 'patch');
        expect(isWriting()).toBe(true);
        fire('finish', 'post');
        fire('finish', 'get');
        expect(isWriting()).toBe(false);
    });
});

describe('afterWrites', () => {
    it('resolves at once without a write, and otherwise once the last write finishes', async () => {
        await expect(afterWrites()).resolves.toBeUndefined();
        fire('start', 'post');
        fire('start', 'put');
        let resolved = false;
        const waiting = afterWrites().then(() => (resolved = true));
        fire('finish', 'post');
        await Promise.resolve();
        expect(resolved).toBe(false);
        fire('finish', 'put');
        await waiting;
        expect(resolved).toBe(true);
    });
});
