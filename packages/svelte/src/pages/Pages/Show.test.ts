// @vitest-environment jsdom
import type { PagesShowProps } from '@halogenhq/core';
import { screen, within } from '@testing-library/svelte';
import { afterEach, expect, it } from 'vitest';
import Show from '@/pages/Pages/Show.svelte';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { part } from '@/test/parts';

afterEach(cleanup);

const profile = {
    page: {
        slug: 'profile',
        title: 'Profile',
        submit: true,
        form: { columns: {}, components: [{ component: 'TextInput', name: 'name', label: 'Name' }] },
    },
    record: { name: 'Linh Tran', version: 'v1' },
    fileUrls: {},
    downloadUrls: {},
    entryUrls: {},
    formActions: {},
    isProfile: true,
    headerWidgets: [],
    footerWidgets: [],
} as unknown as PagesShowProps;

it("sets a profile's titles beside one card with their Save, whether a section is an aside or not", async () => {
    showPage('/admin/profile', { panel: { path: '/admin' } });
    const components = ['Account', 'About you'].map((heading) => ({
        component: 'Section',
        heading,
        aside: heading === 'Account',
        children: profile.page.form.components,
    }));
    const page = { ...profile.page, form: { columns: {}, components } };
    await render(() => part(Show, { ...profile, page } as unknown as PagesShowProps));
    const [save, savePassword] = screen.getAllByRole('button', { name: 'Save changes' });
    const form = save.closest('form')!;
    expect(form.querySelectorAll('[data-halogen-card]')).toHaveLength(1);
    expect(save.closest('[data-slot="card-footer"]')!.className).toContain('col-start-2');
    for (const name of ['Account', 'About you']) {
        const [section] = within(form).getAllByRole('group', { name });
        expect(within(section).getAllByRole('heading', { name })).toHaveLength(1);
        expect(within(section).getByRole('heading').closest('.grid[class*="48rem"]')).toBeTruthy();
    }
    expect(save.closest('form')).not.toBe(savePassword.closest('form'));
});
