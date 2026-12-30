// @vitest-environment jsdom
import { screen } from '@testing-library/vue';
import { cleanup, draw } from '@/test/draw';
import { afterEach, expect, it } from 'vitest';
import { h } from 'vue';
import TableOfContents from '@/components/layouts/table-of-contents.vue';

afterEach(cleanup);

it('marks itself as the section links that the sticky offset adds (UX-006, UX-019, UX-053, UX-029)', () => {
    draw(() => h(TableOfContents, { headings: ['Content', 'Publishing'] }));
    const nav = screen.getByRole('navigation', { name: 'Contents' });
    expect(nav.hasAttribute('data-section-links')).toBe(true);
});
