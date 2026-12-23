// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { guardDrag } from './drag-guard';

afterEach(() => document.body.replaceChildren());

function press(pointerType = 'mouse') {
    const link = document.body.appendChild(document.createElement('a'));
    const released = vi.fn();
    link.addEventListener('mouseup', released);
    let dragging = false;
    const listeners = new Set<() => void>();
    const moves = {
        get: () => dragging,
        subscribe: (listener: () => void) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
    };
    const down = new MouseEvent('pointerdown', { bubbles: true });
    Object.defineProperty(down, 'pointerType', { value: pointerType });
    link.addEventListener('pointerdown', () => guardDrag(down as PointerEvent, moves, Boolean), { once: true });
    link.dispatchEvent(down);
    return {
        drag: (next: boolean) => {
            dragging = next;
            listeners.forEach((listener) => listener());
        },
        release: () => link.dispatchEvent(new MouseEvent('mouseup', { bubbles: true })),
        released,
        listeners,
    };
}

describe('guardDrag', () => {
    it('keeps the release of a press that dragged nothing', () => {
        const { release, released, listeners } = press();
        release();
        expect(released).toHaveBeenCalledOnce();
        expect(listeners.size).toBe(0);
    });

    it('stops the one release that ends a drag, though it was cancelled before', () => {
        const { drag, release, released } = press();
        drag(true);
        drag(false);
        release();
        expect(released).not.toHaveBeenCalled();
        release();
        expect(released).toHaveBeenCalledOnce();
    });

    it('starts no selection until the release', () => {
        const { release } = press();
        const select = () => document.body.dispatchEvent(new Event('selectstart', { bubbles: true, cancelable: true }));
        expect(select()).toBe(false);
        release();
        expect(select()).toBe(true);
    });

    it("waits for no release of a finger's, which releases no mouse", () => {
        expect(press('touch').listeners.size).toBe(0);
    });
});
