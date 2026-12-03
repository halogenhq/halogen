// @vitest-environment jsdom
import { router } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { InfolistRenderer } from '@/components/infolist-renderer';
import type { AnyComponent, Infolist } from '@/types';

// `<WhenVisible>` reads the page itself, so it stands in as the placeholders it shows, marked with the prop it loads.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({ props: { panel: { locale: 'en' }, translations } }),
    WhenVisible: ({ data, fallback }: { data: string; fallback: ReactNode }) => <div data-loads={data}>{fallback}</div>,
}));

const entry = (name: string, label: string, extra = {}) => ({ component: 'TextEntry', name, label, ...extra });

const infolist: Infolist = {
    columns: { sm: 2 },
    components: [
        entry('title', 'Title'),
        entry('secret', 'Secret', { hiddenOn: ['view'] }),
        {
            component: 'Section',
            heading: 'Activity',
            lazy: 'activity',
            children: [entry('word_count', 'Words')],
        },
        {
            component: 'Tabs',
            children: [{ component: 'Tab', key: 'more', label: 'More', children: [entry('slug', 'Slug')] }],
        },
    ] as AnyComponent[],
};

beforeEach(() => {
    vi.spyOn(router, 'replace').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('InfolistRenderer', () => {
    it('shows the entries the View page shows, with their values and links', () => {
        render(
            <InfolistRenderer
                infolist={infolist}
                record={{ title: 'Hello', secret: 'hush', slug: 'hello' }}
                entryUrls={{ title: '/blog/hello' }}
            />,
        );
        expect(screen.getByRole('link', { name: 'Hello' }).getAttribute('href')).toBe('/blog/hello');
        expect(screen.queryByText('Secret')).toBeNull();
        expect(screen.getByRole('group', { name: 'Slug' }).textContent).toContain('hello');
    });

    it('shows placeholders in a lazy section until its entries load, which it asks for when it shows', () => {
        const { container } = render(
            <InfolistRenderer infolist={infolist} record={{ title: 'Hello' }} entryUrls={{}} />,
        );
        expect(screen.queryByRole('group', { name: 'Words' })).toBeNull();
        expect(screen.getByText('Loading Activity…')).toBeTruthy();
        expect(container.querySelector('[data-loads="lazyEntries.activity"]')).toBeTruthy();
    });

    it('shows a lazy section’s entries once they load', () => {
        render(
            <InfolistRenderer
                infolist={infolist}
                record={{ title: 'Hello' }}
                entryUrls={{}}
                lazyEntries={{ activity: { values: { word_count: 3 }, urls: { word_count: '/words' } } }}
            />,
        );
        expect(screen.getByRole('link', { name: '3' }).getAttribute('href')).toBe('/words');
        expect(screen.queryByText('Loading Activity…')).toBeNull();
    });
});
