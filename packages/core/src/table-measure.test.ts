// @vitest-environment jsdom

import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { watchScrollEdges } from './scroll-edges';
import { PIN_END_OVERLAP } from './table-cells';
import { watchPinnedOffsets, watchStickyHeader, watchTableFit } from './table-measure';

const disconnect = vi.fn();
let resize: () => void;

class FakeResizeObserver {
    constructor(callback: () => void) {
        resize = callback;
    }
    observe() {}
    disconnect = disconnect;
}

beforeEach(() => {
    disconnect.mockReset();
    vi.stubGlobal('ResizeObserver', FakeResizeObserver);
    vi.stubGlobal('requestAnimationFrame', (callback: () => void) => {
        callback();
        return 0;
    });
});

afterEach(() => {
    document.body.replaceChildren();
    vi.unstubAllGlobals();
});

function table(head: string) {
    document.body.innerHTML = `<main><header></header><div><table><thead><tr>${head}</tr></thead></table></div></main>`;
    return {
        box: document.querySelector<HTMLElement>('main > div')!,
        element: document.querySelector('table')!,
        head: document.querySelector('thead')!,
    };
}

const rect = (element: Element, values: Partial<DOMRect>) =>
    vi.spyOn(element, 'getBoundingClientRect').mockImplementation(() => values as DOMRect);
const size = (element: Element, sizes: Record<string, number>) =>
    Object.entries(sizes).forEach(([name, value]) =>
        Object.defineProperty(element, name, { configurable: true, writable: true, value }),
    );

it('sticks each pinned column after the widths of those before it', () => {
    const { box } = table(
        '<th data-pinned="start" data-pin-index="1"></th><th data-pinned="start" data-pin-index="0"></th>' +
            '<th></th><th data-pinned="end" data-pin-index="0"></th><th data-pinned="end" data-pin-index="1"></th>',
    );
    for (const head of box.querySelectorAll('th')) rect(head, { width: 100 });
    const stop = watchPinnedOffsets(box);
    const offset = (name: string) => box.style.getPropertyValue(`--pin-${name}`);
    expect([offset('start-0'), offset('start-1')]).toEqual(['0px', '100px']);
    expect([offset('end-1'), offset('end-0')]).toEqual([`${-PIN_END_OVERLAP}px`, `${100 - PIN_END_OVERLAP}px`]);
    stop();
    expect(disconnect).toHaveBeenCalledOnce();
});

it('narrows the gaps of a table that is too wide, then its title, and measures again with a box of another width', () => {
    const { box, element } = table('<th><span data-title-measure></span></th>');
    size(box, { scrollWidth: 700, clientWidth: 600 });
    size(box.querySelector('span')!, { offsetWidth: 400 });
    const stop = watchTableFit(box, element);
    expect(element.hasAttribute('data-tight')).toBe(true);
    expect(box.style.getPropertyValue('--title-measure')).toBe('300px');

    size(box, { scrollWidth: 800 });
    resize();
    expect(box.style.getPropertyValue('--title-measure')).toBe('300px');
    size(box, { clientWidth: 500 });
    resize();
    expect(box.style.getPropertyValue('--title-measure')).toBe('272px');
    size(box, { clientWidth: 800 });
    resize();
    expect(element.hasAttribute('data-tight')).toBe(false);
    expect(box.style.getPropertyValue('--title-measure')).toBe('');
    stop();
    expect(disconnect).toHaveBeenCalledOnce();
});

it("moves the header by what the page's bar covers, and no further than the last row", () => {
    const { box, head } = table('<th data-select-head></th>');
    const cover = document.createElement('div');
    const offset = () => head.style.getPropertyValue('--table-head-offset');
    size(head, { offsetHeight: 40 });
    rect(document.querySelector('main > header')!, { bottom: 60 });
    rect(head.querySelector('th')!, { left: 20, right: 60 });
    const bounds = { top: 100, left: 20, right: 620, height: 400 };
    rect(box, bounds);
    let shown: HTMLElement | null = null;
    const stop = watchStickyHeader(box, head, () => shown);
    expect(offset()).toBe('0px');

    shown = cover;
    bounds.top = -90;
    window.dispatchEvent(new Event('scroll'));
    expect(offset()).toBe('150px');
    expect(cover.style.getPropertyValue('--table-head-offset')).toBe('150px');
    expect(cover.style.getPropertyValue('--table-head-height')).toBe('40px');
    expect(box.style.getPropertyValue('--table-head-height')).toBe('40px');
    expect(cover.style.getPropertyValue('--table-head-start')).toBe('40px');

    bounds.top = -900;
    window.dispatchEvent(new Event('resize'));
    expect(offset()).toBe('360px');

    stop();
    bounds.top = 100;
    window.dispatchEvent(new Event('scroll'));
    expect(offset()).toBe('360px');
});

it('marks the edges that a box scrolls content past, in either direction', () => {
    const [frame, box] = [document.createElement('div'), document.createElement('div')];
    size(box, { clientWidth: 100, scrollWidth: 300, scrollLeft: 0 });
    const edges = () => ['start', 'end'].filter((edge) => frame.hasAttribute(`data-scrolled-${edge}`));
    const stop = watchScrollEdges(frame, box)!;
    const scroll = (scrollLeft: number) => {
        size(box, { scrollLeft });
        box.dispatchEvent(new Event('scroll'));
    };
    expect(edges()).toEqual(['end']);
    scroll(-50);
    expect(edges()).toEqual(['start', 'end']);
    scroll(200);
    expect(edges()).toEqual(['start']);
    stop();
    scroll(0);
    expect(edges()).toEqual(['start']);
    expect(watchScrollEdges(null, box)).toBeUndefined();
});
