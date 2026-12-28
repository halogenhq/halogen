// @vitest-environment jsdom
import { screen, within } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { act, cleanup, draw } from '@/test/draw.svelte';
import { afterEach, describe, expect, it } from 'vitest';
import { part } from '@/test/parts';
import TableOfContents from '@/components/layouts/table-of-contents.svelte';

afterEach(cleanup);

it('marks itself as the section links that the sticky offset adds (UX-006, UX-019, UX-053, UX-029)', () => {
    draw(() => part(TableOfContents, { headings: ['Content', 'Publishing'] }));
    const nav = screen.getByRole('navigation', { name: 'Contents' });
    expect(nav.hasAttribute('data-section-links')).toBe(true);
    // The first link starts at the content's edge, with room for its focus ring inside the scroller.
    expect(nav.className.split(' ')).toEqual(expect.arrayContaining(['-mx-1', 'px-1']));
    expect(nav.querySelector('ul')!.className).not.toMatch(/\bpx-/);
    for (const link of within(nav).getAllByRole('link')) {
        expect(link.className).toContain('focus-visible:ring-ring');
        expect(link.className).not.toContain('focus-visible:outline-2');
    }
});

it('gives sections of one heading one link', () => {
    draw(() => part(TableOfContents, { headings: ['Content', 'Publishing', 'Content'] }));
    expect(screen.getAllByRole('link').map((link) => link.textContent!.trim())).toEqual(['Content', 'Publishing']);
});

it("hides where the form's sections sit side by side, from the size of their row", () => {
    draw(() => part(TableOfContents, { headings: ['Content', 'Publishing'], hiddenFrom: '3xl' }));
    const nav = screen.getByRole('navigation', { name: 'Contents' });
    expect(nav.className.split(' ')).toContain('@3xl/form:hidden');
    cleanup();

    draw(() => part(TableOfContents, { headings: ['Content', 'Publishing'] }));
    expect(screen.getByRole('navigation', { name: 'Contents' }).className).not.toContain('hidden');
});

describe('the current section', () => {
    // Each section's top on screen, as the page scrolls; the bars end 100 px down.
    function page(tops: Record<string, number>, { scrollY = 0, foot = false } = {}) {
        document.documentElement.style.scrollPaddingTop = '100px';
        Object.defineProperty(window, 'scrollY', { configurable: true, value: scrollY });
        const scrollHeight = foot ? scrollY + window.innerHeight : 5000;
        Object.defineProperty(document.documentElement, 'scrollHeight', { configurable: true, value: scrollHeight });
        for (const [heading, top] of Object.entries(tops)) {
            const section = document.getElementById(`section-${heading.toLowerCase().replace(' ', '-')}`)!;
            section.getBoundingClientRect = () => ({ top }) as DOMRect;
        }
    }
    const scroll = () =>
        act(async () => {
            await fireEvent.scroll(window);
            await new Promise((resolve) => requestAnimationFrame(resolve));
        });
    const marked = () => screen.getByRole('link', { current: 'location' }).textContent;

    function renderForm() {
        draw(() => [
            part(TableOfContents, { headings: ['Content', 'Publishing', 'Search engines'] }),
            part('section', { id: 'section-content' }),
            part('section', { id: 'section-publishing' }),
            part('section', { id: 'section-search-engines' }),
        ]);
    }

    afterEach(() => {
        document.documentElement.style.scrollPaddingTop = '';
    });

    it('is the last whose top has reached the bars, where a link scrolls it, and the first before any has', async () => {
        renderForm();
        page({ Content: 150, Publishing: 900, 'Search engines': 1500 });
        await scroll();
        expect(marked()).toBe('Content');

        // The end of Content still shows under the bars, and Publishing starts right under them.
        page({ Content: -800, Publishing: 100, 'Search engines': 700 }, { scrollY: 900 });
        await scroll();
        expect(marked()).toBe('Publishing');
    });

    it('is the last at the foot of the page, which the last sections never scroll up to the bars from', async () => {
        renderForm();
        page({ Content: -1700, Publishing: -10, 'Search engines': 670 }, { scrollY: 2156, foot: true });
        await scroll();
        expect(marked()).toBe('Search engines');
    });

    it('is the one whose link the user followed, until they scroll on their own', async () => {
        renderForm();
        page({ Content: -1100, Publishing: 320, 'Search engines': 850 }, { scrollY: 2156, foot: true });
        await fireEvent.click(screen.getByRole('link', { name: 'Publishing' }));
        await scroll();
        expect(marked(), 'though the foot keeps it from the bars').toBe('Publishing');

        await fireEvent.wheel(window);
        await scroll();
        expect(marked()).toBe('Search engines');
    });
});
