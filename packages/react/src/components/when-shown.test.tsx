// @vitest-environment jsdom
import { router } from '@inertiajs/react';
import { act, cleanup, render } from '@testing-library/react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { WhenShown } from '@/components/when-shown';

// What the observer reports at once, oldest first, as a busy page does when its layout moves twice before it runs.
let report: (...shown: boolean[]) => void;

beforeEach(() => {
    vi.stubGlobal(
        'IntersectionObserver',
        class {
            observe = vi.fn();
            disconnect = vi.fn();
            constructor(callback: IntersectionObserverCallback) {
                report = (...shown) =>
                    callback(
                        shown.map((isIntersecting) => ({ isIntersecting }) as IntersectionObserverEntry),
                        this as never,
                    );
            }
        },
    );
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

function renderWidget() {
    const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
    render(
        <WhenShown prop="widget:new-subscribers" fallback={<p>Loading</p>}>
            <p>Loaded</p>
        </WhenShown>,
    );
    return reload;
}

it('loads its prop when the last change that the observer reports shows it', () => {
    const reload = renderWidget();
    act(() => report(false, true));
    expect(reload).toHaveBeenCalledOnce();
    expect(reload.mock.calls[0][0]).toMatchObject({ only: ['widget:new-subscribers'] });
});

it('waits when the last change that the observer reports hides it', () => {
    const reload = renderWidget();
    act(() => report(true, false));
    expect(reload).not.toHaveBeenCalled();
});
