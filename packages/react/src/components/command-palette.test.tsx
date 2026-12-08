// @vitest-environment jsdom
import { forgetUserStorage } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { checkPattern, setPlatform, settle } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { CommandPalette } from '@/components/command-palette';
import { useKeyBindings } from '@/hooks/use-key-bindings';

beforeEach(() => setPlatform('other'));

afterEach(() => {
    cleanup();
    forgetUserStorage();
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

    it('lines up the secondary text of its rows in a column at their end, whatever their labels (B12)', () => {
        const records = [{ slug: 'posts', label: 'Post', key: '12', title: 'A very long title of a post', edit: true }];
        window.localStorage.setItem('halogen:recent-records', JSON.stringify({ user: '1', records }));
        page();
        palette();
        for (const [option, detail] of [
            [/^A very long title/, 'Post'],
            [/^Comments/, 'Community'],
        ] as const) {
            const row = screen.getByRole('option', { name: option });
            const text = [...row.querySelectorAll('span')].find((span) => span.textContent === detail)!;
            expect(text.className).toContain('w-1/3');
            expect(text.className).toContain('shrink-0');
            expect(text.previousElementSibling!.className).toContain('min-w-0 flex-1 truncate');
        }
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

    it("offers the page's actions with their keys, which run them from the palette too", () => {
        page();
        const publish = vi.fn();
        const onOpenChange = vi.fn();
        function Publish() {
            useKeyBindings([{ id: 'publish', label: 'Publish', keys: 'mod+shift+p', run: publish }]);
            return null;
        }
        const { rerender } = render(<Publish />);
        rerender(
            <>
                <Publish />
                <CommandPalette open onOpenChange={onOpenChange} onShowShortcuts={() => {}} />
            </>,
        );
        const option = screen.getByRole('option', { name: /^Publish/ });
        expect(option.getAttribute('aria-keyshortcuts')).toBe('Control+Shift+P');
        expect(screen.getByRole('option', { name: /^Keyboard shortcuts/ }).getAttribute('aria-keyshortcuts')).toBe('?');

        fireEvent.keyDown(screen.getByRole('combobox'), { key: 'P', code: 'KeyP', ctrlKey: true, shiftKey: true });
        expect(onOpenChange).toHaveBeenCalledWith(false);
    });

    // UI SDK's Command is a combobox whose listbox is always shown, and Escape closes the palette rather than the list,
    // which `checkPattern`'s combobox doesn't describe: the combobox's own parts are checked by hand.
    it('is a combobox over an always-shown listbox in a modal dialog, which Escape closes back to the focus', async () => {
        page();
        function Palette() {
            const [open, setOpen] = useState(false);
            return (
                <>
                    <button onClick={() => setOpen(true)}>Search</button>
                    <CommandPalette open={open} onOpenChange={setOpen} onShowShortcuts={() => {}} />
                </>
            );
        }
        render(<Palette />);
        const search = screen.getByRole('button', { name: 'Search' });
        const open = async () => {
            act(() => search.focus());
            await act(async () => {
                fireEvent.click(search);
                await settle();
            });
        };

        await open();
        const input = screen.getByRole('combobox');
        expect(document.activeElement).toBe(input);
        expect(input.getAttribute('aria-expanded')).toBe('true');
        const list = document.getElementById(input.getAttribute('aria-controls')!);
        expect(list?.getAttribute('role')).toBe('listbox');
        expect(input.getAttribute('aria-activedescendant')).toBe(screen.getByRole('option', { name: 'Dashboard' }).id);
        fireEvent.keyDown(input, { key: 'ArrowDown' });
        expect(input.getAttribute('aria-activedescendant')).toBe(screen.getByRole('option', { name: 'Posts' }).id);

        await act(async () => {
            await checkPattern(document.body, 'dialog');
        });
        expect(screen.queryByRole('dialog')).toBeNull();
        expect(document.activeElement).toBe(search);
    });
});
