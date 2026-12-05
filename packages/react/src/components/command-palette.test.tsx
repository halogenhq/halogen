// @vitest-environment jsdom
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { CommandPalette } from '@/components/command-palette';
import { clearRecentRecords } from '@/hooks/use-recent-records';

beforeAll(() => {
    // cmdk measures its list and scrolls to the selected item, which jsdom doesn't.
    globalThis.ResizeObserver ??= class {
        observe() {}
        unobserve() {}
        disconnect() {}
    };
    Element.prototype.scrollIntoView ??= () => {};
});

afterEach(() => {
    cleanup();
    clearRecentRecords();
    vi.mocked(usePage).mockReset();
});

/** The page the palette opens on, as `user`, with the sidebar the server gave them. */
function page(props: Record<string, unknown> = {}, user = 1) {
    vi.mocked(usePage).mockReturnValue({
        props: {
            panel: {
                locale: 'en',
                path: '/admin',
                navigation: [
                    { items: [{ label: 'Posts', url: '/admin/posts', activePattern: '/admin/posts*' }] },
                    {
                        label: 'Community',
                        items: [{ label: 'Comments', url: '/admin/comments', activePattern: '/admin/comments*' }],
                    },
                ],
            },
            translations,
            auth: { user: { id: user, name: 'Ada', email: null, avatarUrl: null } },
            ...props,
        },
    } as unknown as ReturnType<typeof usePage>);
}

function palette() {
    render(<CommandPalette open onOpenChange={() => {}} onShowShortcuts={() => {}} />);
}

describe('CommandPalette', () => {
    it("offers the sidebar's pages, which leave out the resources the user can't list", () => {
        page();
        palette();
        expect(screen.getByRole('option', { name: 'Dashboard' })).toBeTruthy();
        expect(screen.getByRole('option', { name: 'Posts' })).toBeTruthy();
        expect(screen.getByRole('option', { name: /^Comments/ })).toBeTruthy();
        expect(screen.queryByRole('option', { name: /Staff/ })).toBeNull();
        expect(screen.getByRole('option', { name: /Keyboard shortcuts/ })).toBeTruthy();
    });

    it('offers Create on a list whose policy lets the user create', () => {
        const resource = { slug: 'posts', modelLabel: 'post' };
        page({ resource, canCreate: true });
        palette();
        expect(screen.getByRole('option', { name: 'Create post' })).toBeTruthy();
        cleanup();

        page({ resource, canCreate: false });
        palette();
        expect(screen.queryByRole('option', { name: 'Create post' })).toBeNull();
    });

    it("offers the records the user opened last, and none of another user's", () => {
        const records = [{ slug: 'posts', label: 'Post', key: '12', title: 'Rust 2027', edit: true }];
        window.localStorage.setItem('halogen:recent-records', JSON.stringify({ user: '1', records }));

        page();
        palette();
        expect(screen.getByRole('option', { name: /^Rust 2027/ })).toBeTruthy();
        cleanup();

        page({}, 2);
        palette();
        expect(screen.queryByRole('option', { name: /Rust 2027/ })).toBeNull();
    });
});
