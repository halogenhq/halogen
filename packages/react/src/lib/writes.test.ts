// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { isWriting } from '@/lib/writes';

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
