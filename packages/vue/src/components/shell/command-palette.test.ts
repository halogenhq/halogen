// @vitest-environment jsdom
import { forgetUserStorage } from '@halogenhq/core';
import { setPlatform } from '@ui-sdk/core/testing';
import { screen } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { h } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { CommandPalette } from '@/components/shell/command-palette';
import { english } from '@/test/catalog';

beforeEach(() => setPlatform('other'));

afterEach(() => {
    cleanup();
    forgetUserStorage();
});

function page() {
    showPage('/admin', {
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
    });
}

const palettes = (open = true, onOpenChange: (open: boolean) => void = () => {}) =>
    h(CommandPalette, { open, 'onUpdate:open': onOpenChange });
const palette = () => render(() => palettes());

describe('CommandPalette', () => {
    it('searches in a field named by its placeholder, over hints for its keys', async () => {
        page();
        await palette();
        const input = screen.getByRole('combobox', { name: 'Search pages, actions and records' });
        expect(input.dataset.slot).toBe('command-input');
        const hints = screen.getByText('Move').closest('[aria-hidden="true"]') as HTMLElement;
        // UI SDK wraps a key's name in a left-to-right isolate.
        expect(hints.textContent?.trim()).toBe('Move OpenEsc Close');
        expect(hints.querySelectorAll('[data-slot="kbd"]')).toHaveLength(4);
    });

    it('hints Escape by the word on its key, as Apple writes it on the key too', async () => {
        setPlatform('apple');
        page();
        await palette();
        const hints = screen.getByText('Move').closest('[aria-hidden="true"]');
        expect(hints?.textContent).toContain('Esc Close');
        expect(hints?.textContent).not.toContain('⎋');
    });
});
