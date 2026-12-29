// @vitest-environment jsdom
import { forgetUserStorage } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { setPlatform } from '@ui-sdk/core/testing';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { CommandPalette } from '@/components/shell/command-palette';
import { english } from '@/test/catalog';

beforeEach(() => setPlatform('other'));

afterEach(() => {
    cleanup();
    forgetUserStorage();
    vi.mocked(usePage).mockReset();
});

function page() {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin',
        props: {
            panel: {
                locale: 'en',
                catalogUrl: english,
                path: '/admin',
                navigation: [
                    { items: [{ label: 'Posts', url: '/admin/posts', activePattern: '/admin/posts*' }] },
                    {
                        label: 'Community',
                        items: [{ label: 'Comments', url: '/admin/comments', activePattern: '/admin/comments*' }],
                    },
                ],
            },
            auth: { user: { id: 1, name: 'Ada', email: null, avatarUrl: null } },
        },
    } as unknown as ReturnType<typeof usePage>);
}

function palette() {
    render(<CommandPalette open onOpenChange={() => {}} onShowShortcuts={() => {}} />);
}

describe('CommandPalette', () => {
    it('searches in a field named by its placeholder, over hints for its keys', () => {
        page();
        palette();
        const input = screen.getByRole('combobox', { name: 'Search pages, actions and records' });
        expect(input.dataset.slot).toBe('command-input');
        const hints = screen.getByText('Move').closest('[aria-hidden="true"]') as HTMLElement;
        // UI SDK wraps a key's name in a left-to-right isolate.
        expect(hints.textContent).toBe('MoveOpenEscClose');
        expect(hints.querySelectorAll('[data-slot="kbd"]')).toHaveLength(4);
    });

    it('hints Escape by the word on its key, as Apple writes it on the key too', () => {
        setPlatform('apple');
        page();
        palette();
        const hints = screen.getByText('Move').closest('[aria-hidden="true"]');
        expect(hints?.textContent).toContain('EscClose');
        expect(hints?.textContent).not.toContain('⎋');
    });
});
