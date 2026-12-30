// @vitest-environment jsdom
import { screen } from '@testing-library/svelte';
import { cleanup, draw } from '@/test/draw.svelte';
import { afterEach, expect, it } from 'vitest';
import { part } from '@/test/parts';
import TableOfContents from '@/components/layouts/table-of-contents.svelte';

afterEach(cleanup);

it('marks itself as the section links that the sticky offset adds (UX-006, UX-019, UX-053, UX-029)', () => {
    draw(() => part(TableOfContents, { headings: ['Content', 'Publishing'] }));
    const nav = screen.getByRole('navigation', { name: 'Contents' });
    expect(nav.hasAttribute('data-section-links')).toBe(true);
});
