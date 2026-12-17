// @vitest-environment jsdom
import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { TableOfContents } from '@/components/layouts/table-of-contents';

afterEach(cleanup);

it('marks itself as the section links that the sticky offset adds, at their height, with targets that reach it (UX-006, UX-019, UX-053, UX-029)', () => {
    render(<TableOfContents headings={['Content', 'Publishing']} />);
    const nav = screen.getByRole('navigation', { name: 'Contents' });
    expect(nav.hasAttribute('data-section-links')).toBe(true);
    expect(nav.className).toContain('h-(--section-links-height)');
    // The first link starts at the content's edge, with room for its focus ring inside the scroller.
    expect(nav.className.split(' ')).toEqual(expect.arrayContaining(['-mx-1', 'px-1']));
    expect(nav.querySelector('ul')!.className).not.toMatch(/\bpx-/);
    for (const link of within(nav).getAllByRole('link')) {
        expect(link.className).toContain('pointer-coarse:min-h-(--section-links-height)');
        expect(link.className).toContain('focus-visible:ring-3');
        expect(link.className).not.toContain('focus-visible:outline-2');
    }
});

it("hides where the form's sections sit side by side, from the size of their row", () => {
    render(<TableOfContents headings={['Content', 'Publishing']} hiddenFrom="3xl" />);
    const nav = screen.getByRole('navigation', { name: 'Contents' });
    expect(nav.className.split(' ')).toContain('@3xl/form:hidden');
    cleanup();

    render(<TableOfContents headings={['Content', 'Publishing']} />);
    expect(screen.getByRole('navigation', { name: 'Contents' }).className).not.toContain('hidden');
});
