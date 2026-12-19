import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { watchStuck } from './stuck';

afterEach(() => vi.unstubAllGlobals());

const disconnect = vi.fn();
// What the observer reports at once, oldest first.
let report: (...entries: Partial<IntersectionObserverEntry>[]) => void = () => {};

beforeEach(() => {
    disconnect.mockClear();
    vi.stubGlobal(
        'IntersectionObserver',
        class {
            observe = vi.fn();
            disconnect = disconnect;
            constructor(callback: IntersectionObserverCallback) {
                report = (...entries) => callback(entries as IntersectionObserverEntry[], this as never);
            }
        },
    );
});

const rootBounds = { bottom: 859 } as DOMRectReadOnly;
const at = (bottom: number, intersectionRatio: number): Partial<IntersectionObserverEntry> => ({
    intersectionRatio,
    rootBounds,
    boundingClientRect: { bottom } as DOMRectReadOnly,
});

function watched() {
    const marks: boolean[] = [];
    const bar = { toggleAttribute: (_: string, on: boolean) => marks.push(on) } as unknown as Element;
    return { marks, stop: watchStuck(bar) };
}

it('marks a bar while the bottom of the window holds it, and not where it rests or leaves at the top', () => {
    const { marks, stop } = watched();
    report(at(860, 0.98));
    report(at(828, 1));
    report(at(20, 0.4));
    expect(marks).toEqual([true, false, false]);
    stop();
    expect(disconnect).toHaveBeenCalledOnce();
});

it('marks a bar by the last change that the observer reports at once', () => {
    const { marks } = watched();
    report(at(860, 0.98), at(828, 1));
    report(at(828, 1), at(860, 0.98));
    expect(marks).toEqual([false, true]);
});
