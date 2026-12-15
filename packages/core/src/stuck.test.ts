import { afterEach, expect, it, vi } from 'vitest';
import { watchStuck } from './stuck';

afterEach(() => vi.unstubAllGlobals());

it('marks a bar while the bottom of the window holds it, and not where it rests or leaves at the top', () => {
    let report: (entry: Partial<IntersectionObserverEntry>) => void = () => {};
    const disconnect = vi.fn();
    vi.stubGlobal(
        'IntersectionObserver',
        class {
            observe = vi.fn();
            disconnect = disconnect;
            constructor(callback: IntersectionObserverCallback) {
                report = (entry) => callback([entry as IntersectionObserverEntry], this as never);
            }
        },
    );
    const marks: boolean[] = [];
    const bar = { toggleAttribute: (_: string, on: boolean) => marks.push(on) } as unknown as Element;
    const stop = watchStuck(bar);
    const rootBounds = { bottom: 859 } as DOMRectReadOnly;
    const at = (bottom: number, intersectionRatio: number) =>
        report({ intersectionRatio, rootBounds, boundingClientRect: { bottom } as DOMRectReadOnly });
    at(860, 0.98);
    at(828, 1);
    at(20, 0.4);
    expect(marks).toEqual([true, false, false]);
    stop();
    expect(disconnect).toHaveBeenCalledOnce();
});
