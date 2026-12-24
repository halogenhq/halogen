// @vitest-environment jsdom
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick, ref } from 'vue';
import {
    MessageScroller,
    MessageScrollerButton,
    MessageScrollerContent,
    MessageScrollerItem,
    MessageScrollerProvider,
    MessageScrollerViewport,
    useMessageScroller,
} from '@/components/ui/message-scroller';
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
    await nextTick();
    await new Promise((resolve) => setTimeout(resolve, 60));
};

type Scroller = ReturnType<typeof useMessageScroller>;

function chat(props: Record<string, unknown> = {}, given = 10) {
    const ids = ref(Array.from({ length: given }, (_, index) => index));
    let scroller!: Scroller;
    const Take = {
        setup() {
            scroller = useMessageScroller();
            return () => null;
        },
    };
    render(
        () => () =>
            h(MessageScrollerProvider, props, () => [
                h(Take),
                h(MessageScroller, () => [
                    h(MessageScrollerViewport, () =>
                        h(MessageScrollerContent, () =>
                            ids.value.map((id) =>
                                h(MessageScrollerItem, { key: id, messageId: `${id}` }, () => `Message ${id}`),
                            ),
                        ),
                    ),
                    h(MessageScrollerButton),
                ]),
            ]),
    );
    return { ids, scroller };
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
        const { ids } = chat({ defaultScrollPosition: 'end', autoScroll: true });
        await settled();
        ids.value.push(10);
        await settled();
        expect(viewport().scrollTop).toBe(11 * ITEM - VIEW);

        await fireEvent.wheel(viewport());
        viewport().scrollTop = 300;
        await fireEvent.scroll(viewport());
        ids.value.push(11);
        await settled();
        expect(viewport().scrollTop).toBe(300);
    });

    it('goes to a message by its id, and says so when there is none', async () => {
        const { scroller } = chat({ defaultScrollPosition: 'end' });
        await settled();
        expect(scroller.scrollToMessage('4', { align: 'start', behavior: 'auto' })).toBe(true);
        await settled();
        expect(viewport().scrollTop).toBe(4 * ITEM);
        expect(scroller.scrollToMessage('missing')).toBe(false);
    });

    it('keeps the message in view as earlier ones come before it', async () => {
        const { ids } = chat({ defaultScrollPosition: 'end' });
        await settled();
        await fireEvent.wheel(viewport());
        viewport().scrollTop = 300;
        await fireEvent.scroll(viewport());
        await settled();
        ids.value = [-3, -2, -1, ...ids.value];
        await settled();
        expect(viewport().scrollTop).toBe(300 + 3 * ITEM);
    });
});
