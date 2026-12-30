// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, it } from 'vitest';
import { TableOfContents } from '@/components/layouts/table-of-contents';

afterEach(cleanup);

it('marks itself as the section links that the sticky offset adds (UX-006, UX-019, UX-053, UX-029)', () => {
    render(<TableOfContents headings={['Content', 'Publishing']} />);
    const nav = screen.getByRole('navigation', { name: 'Contents' });
    expect(nav.hasAttribute('data-section-links')).toBe(true);
});
