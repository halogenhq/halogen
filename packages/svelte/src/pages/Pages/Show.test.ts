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

it("titles a profile's fields beside the panel's own sections, two of which need no links to them", async () => {
    showPage('/admin/profile', { panel: { path: '/admin' } });
    await render(() => part(Show, profile));
    const details = screen.getByRole('group', { name: 'Your details' });
    expect(within(details).getByRole('textbox', { name: 'Name' })).toBeTruthy();
    expect(within(details).getByRole('button', { name: 'Save changes' })).toBeTruthy();
    expect(details.querySelectorAll('[data-halogen-card]')).toHaveLength(1);
    const password = screen.getByRole('group', { name: 'Update password' });
    expect(within(password).getByRole('button', { name: 'Save changes' })).toBeTruthy();
    expect(screen.queryByRole('navigation', { name: 'Contents' })).toBeNull();
    cleanup();
    const accountDeletion = { url: '/admin/profile' };
    await render(() => part(Show, { ...profile, accountDeletion } as unknown as PagesShowProps));
    const contents = await screen.findByRole('navigation', { name: 'Contents' });
    expect([...contents.querySelectorAll('a')].map((link) => link.textContent)).toEqual([
        'Your details',
        'Update password',
        'Delete account',
    ]);
});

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

it("leaves the password's form and its link out of the profile on a panel without a password login", async () => {
    showPage('/admin/profile', { panel: { path: '/admin' } });
    const components = ['Account', 'About you'].map((heading) => ({
        component: 'Section',
        heading,
        children: profile.page.form.components,
    }));
    const passwordless = {
        ...profile,
        page: { ...profile.page, slug: 'profile', form: { columns: {}, components } },
        isProfile: true,
        withoutPasswordLogin: true,
        accountDeletion: { url: '/admin/profile' },
    } as unknown as PagesShowProps;
    await render(() => part(Show, passwordless));
    const contents = await screen.findByRole('navigation', { name: 'Contents' });
    expect([...contents.querySelectorAll('a')].map((link) => link.textContent)).toEqual([
        'Account',
        'About you',
        'Delete account',
    ]);
    expect(screen.queryByRole('group', { name: 'Update password' })).toBeNull();
});

it('names no details in a profile that holds AI access alone', async () => {
    const page = {
        ...profile.page,
        slug: 'profile',
        form: { columns: {}, components: [{ component: 'AiAccess', name: 'ai_access' }] },
    };
    const aiAlone = {
        ...profile,
        page,
        isProfile: true,
        accountDeletion: { url: '/admin/profile' },
    } as unknown as PagesShowProps;
    showPage('/admin/profile', { panel: { path: '/admin' } });
    await render(() => part(Show, aiAlone));
    expect(await screen.findByRole('group', { name: 'Update password' })).toBeTruthy();
    expect(screen.queryByRole('group', { name: 'Your details' })).toBeNull();
    expect(screen.queryByRole('link', { name: 'Your details' })).toBeNull();
});
