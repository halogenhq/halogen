// @vitest-environment jsdom
import { fireEvent, screen } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { tick } from 'svelte';
import Chat from '@/test/chat.svelte';
import { render } from '@/test/render';

const VIEW = 200;
const ITEM = 100;

const of = (slot: string) => [...document.querySelectorAll<HTMLElement>(`[data-slot="message-scroller-${slot}"]`)];
const viewport = () => of('viewport')[0];
const top = (scroller: Element) => (scroller as HTMLElement).scrollTop;

// jsdom lays nothing out: each item is 100 px high in a viewport of 200, one after the other.
beforeEach(() => {
    const prototype = HTMLElement.prototype;
    vi.spyOn(prototype, 'clientHeight', 'get').mockReturnValue(VIEW);
    vi.spyOn(prototype, 'scrollHeight', 'get').mockImplementation(() => of('item').length * ITEM);
    vi.spyOn(prototype, 'getBoundingClientRect').mockImplementation(function (this: HTMLElement) {
        const index = of('item').indexOf(this);
        if (index < 0) return { top: 0, bottom: VIEW, height: VIEW, left: 0, right: 0 } as DOMRect;
        const start = index * ITEM - top(viewport());
        return { top: start, bottom: start + ITEM, height: ITEM, left: 0, right: 0 } as DOMRect;
    });
    prototype.scrollTo = function (this: HTMLElement, options?: ScrollToOptions | number) {
        this.scrollTop = (options as ScrollToOptions).top ?? 0;
        this.dispatchEvent(new Event('scroll'));
    } as typeof prototype.scrollTo;
});

afterEach(() => {
    vi.restoreAllMocks();
    delete (HTMLElement.prototype as Partial<HTMLElement>).scrollTo;
});

const settled = async () => {
    await tick();
    await new Promise((resolve) => setTimeout(resolve, 60));
};

function chat(given: Record<string, unknown>) {
    const props = $state({ ids: Array.from({ length: 10 }, (_, index) => index), ...given });
    render(Chat, props);
    return props;
}

describe('the message scroller', () => {
    it.each([
        ['start', 0],
        ['end', 10 * ITEM - VIEW],
    ])('opens at its %s', async (defaultScrollPosition, scrollTop) => {
        chat({ defaultScrollPosition });
        await settled();
        expect(viewport().scrollTop).toBe(scrollTop);
        expect(viewport().hasAttribute('data-pending-scroll')).toBe(false);
    });

    it('offers the end once the user scrolls up, and goes there', async () => {
        chat({ defaultScrollPosition: 'end' });
        await settled();
        const button = screen.getByText('Scroll to end').closest('button')!;
        expect(button.dataset.active).toBe('false');
        await fireEvent.wheel(viewport());
        viewport().scrollTop = 300;
        await fireEvent.scroll(viewport());
        await settled();
        expect(button.dataset.active).toBe('true');
        await fireEvent.click(button);
        await settled();
        expect(viewport().scrollTop).toBe(10 * ITEM - VIEW);
        expect(button.dataset.active).toBe('false');
    });

    it('follows a new message at the end, and stays where the user reads', async () => {
        const props = chat({ defaultScrollPosition: 'end', autoScroll: true });
        await settled();
        props.ids.push(10);
        await settled();
        expect(viewport().scrollTop).toBe(11 * ITEM - VIEW);

        await fireEvent.wheel(viewport());
        viewport().scrollTop = 300;
        await fireEvent.scroll(viewport());
        props.ids.push(11);
        await settled();
        expect(viewport().scrollTop).toBe(300);
    });

    it('keeps the message in view as earlier ones come before it', async () => {
        const props = chat({ defaultScrollPosition: 'end' });
        await settled();
        await fireEvent.wheel(viewport());
        viewport().scrollTop = 300;
        await fireEvent.scroll(viewport());
        await settled();
        props.ids = [-3, -2, -1, ...props.ids];
        await settled();
        expect(viewport().scrollTop).toBe(300 + 3 * ITEM);
    });
});
