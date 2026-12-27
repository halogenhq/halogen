// @vitest-environment jsdom
import type { PagesShowProps } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen, within } from '@testing-library/vue';
import { h, nextTick } from 'vue';
import { afterEach, expect, it, vi } from 'vitest';
import Show from '@/pages/Pages/Show.vue';
import { cleanup, render, showPage } from '@/test/draw';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

type Props = PagesShowProps;

const settings = {
    page: {
        slug: 'settings',
        title: 'Settings',
        submit: true,
        form: { columns: {}, components: [{ component: 'TextInput', name: 'site_name', label: 'Site name' }] },
    },
    record: { site_name: 'The Forge', version: 'v1' },
    fileUrls: {},
    downloadUrls: {},
    entryUrls: {},
    formActions: {},
    isProfile: false,
    headerWidgets: [],
    footerWidgets: [],
} as unknown as Props;

it("asks which value to keep when another save overtook the page's, and saves the choice on its version", async () => {
    const patch = vi.spyOn(router, 'patch').mockImplementation(() => {});
    await render(() => h(Show, settings));
    await fireEvent.input(await screen.findByRole('textbox', { name: 'Site name' }), {
        target: { value: 'The Anvil' },
    });
    await fireEvent.click(screen.getByRole('button', { name: 'Save changes' }));
    const [, sent, options] = patch.mock.calls[0];
    expect(sent).toEqual({ site_name: 'The Anvil', version: 'v1' });

    const conflict = { theirs: { site_name: 'The Kiln' }, version: 'v2' };
    void options?.onSuccess?.({ props: {}, flash: { conflict } } as never, undefined as never);
    expect(await screen.findByRole('alertdialog', { name: 'Someone else saved changes first' })).toBeTruthy();
    await fireEvent.click(screen.getByRole('radio', { name: 'Use theirs' }));
    await fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    await vi.waitFor(() => expect(patch).toHaveBeenCalledTimes(2));
    expect(patch.mock.calls[1][1]).toEqual({ site_name: 'The Kiln', version: 'v2' });
});

it("holds a one-card form's Save in the card's footer, and in the bar of a phone", async () => {
    const width = vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1280);
    const saveIn = (place: string) => screen.getByRole('button', { name: 'Save changes' }).closest(place);
    await render(() => h(Show, settings));
    expect(saveIn('[data-slot="card-footer"]')).toBeTruthy();
    expect(saveIn('[data-sticky-action-bar]')).toBeNull();
    cleanup();
    width.mockReturnValue(390);
    await render(() => h(Show, settings));
    expect(saveIn('[data-slot="card-footer"]')).toBeNull();
    expect(saveIn('[data-sticky-action-bar]')).toBeTruthy();
});

it("lists a profile's sections, the panel's own among them, and holds each form's button in its own", async () => {
    const section = { component: 'Section', heading: 'About you', children: settings.page.form.components };
    const profile = {
        ...settings,
        page: { ...settings.page, slug: 'profile', form: { columns: {}, components: [section] } },
        isProfile: true,
        accountDeletion: { url: '/admin/profile' },
    } as unknown as Props;
    await render(() => h(Show, profile));
    const contents = await screen.findByRole('navigation', { name: 'Contents' });
    expect([...contents.querySelectorAll('a')].map((link) => link.textContent)).toEqual([
        'About you',
        'Update password',
        'Delete account',
    ]);
    expect(await screen.findByRole('button', { name: 'Delete account' })).toBeTruthy();
    for (const link of contents.querySelectorAll('a')) {
        expect(document.getElementById(link.hash.slice(1)), link.hash).not.toBeNull();
    }
    const [form, passwordForm] = screen
        .getAllByRole('button', { name: 'Save changes' })
        .map((button) => button.closest('form'));
    expect(form?.textContent).toContain('About you');
    expect(passwordForm).not.toBe(form);
});

it("titles a profile's fields beside the panel's own sections, two of which need no links to them", async () => {
    const profile = { ...settings, page: { ...settings.page, slug: 'profile' }, isProfile: true } as unknown as Props;
    await render(() => h(Show, profile));
    const details = screen.getByRole('group', { name: 'Your details' });
    expect(within(details).getByRole('textbox', { name: 'Site name' })).toBeTruthy();
    expect(within(details).getByRole('button', { name: 'Save changes' })).toBeTruthy();
    expect(details.querySelectorAll('[data-halogen-card]')).toHaveLength(1);
    const password = screen.getByRole('group', { name: 'Update password' });
    expect(within(password).getByRole('button', { name: 'Save changes' })).toBeTruthy();
    expect(screen.queryByRole('navigation', { name: 'Contents' })).toBeNull();
    cleanup();
    const accountDeletion = { url: '/admin/profile' };
    await render(() => h(Show, { ...profile, accountDeletion } as unknown as Props));
    const contents = await screen.findByRole('navigation', { name: 'Contents' });
    expect([...contents.querySelectorAll('a')].map((link) => link.textContent)).toEqual([
        'Your details',
        'Update password',
        'Delete account',
    ]);
});

it("sets a profile's titles beside one card with their Save, and the person's initials for a portrait", async () => {
    const components = [
        { component: 'Section', heading: 'Account', aside: true, children: settings.page.form.components },
        {
            component: 'Section',
            heading: 'About you',
            children: [{ component: 'FileUpload', name: 'avatar', label: 'Portrait', avatar: true, image: true }],
        },
    ];
    const profile = {
        ...settings,
        page: { ...settings.page, slug: 'profile', form: { columns: {}, components } },
        isProfile: true,
    } as unknown as Props;
    showPage('/admin/profile', { auth: { user: { id: 1, name: 'Linh Tran', email: 'linh@example.com' } } });
    await render(() => h(Show, profile));
    expect(await screen.findByText('LT')).toBeTruthy();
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

it('says that a save the network dropped was not saved, and sends it again', async () => {
    const patch = vi.spyOn(router, 'patch').mockImplementation(() => {});
    await render(() => h(Show, settings));
    await fireEvent.input(await screen.findByRole('textbox', { name: 'Site name' }), {
        target: { value: 'The Anvil' },
    });
    await fireEvent.click(screen.getByRole('button', { name: 'Save changes' }));
    const [, , options] = patch.mock.calls[0];
    options?.onStart?.({} as never);
    await nextTick();
    expect(screen.getByRole('status').textContent).toBe('Saving…');

    expect(options?.onNetworkError?.(new Error('dropped') as never)).toBe(false);
    options?.onFinish?.({} as never);
    await nextTick();
    expect(screen.getByRole('alert').textContent).toContain('Not saved');
    await fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Save changes' }));
    expect(patch).toHaveBeenCalledTimes(2);
});

it("leaves the password's form and its link out of the profile on a panel without a password login", async () => {
    const components = ['Account', 'About you'].map((heading) => ({
        component: 'Section',
        heading,
        children: settings.page.form.components,
    }));
    const passwordless = {
        ...settings,
        page: { ...settings.page, slug: 'profile', form: { columns: {}, components } },
        isProfile: true,
        withoutPasswordLogin: true,
        accountDeletion: { url: '/admin/profile' },
    } as unknown as Props;
    await render(() => h(Show, passwordless));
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
        ...settings.page,
        slug: 'profile',
        form: { columns: {}, components: [{ component: 'AiAccess', name: 'ai_access' }] },
    };
    const profile = {
        ...settings,
        page,
        isProfile: true,
        accountDeletion: { url: '/admin/profile' },
    } as unknown as Props;
    await render(() => h(Show, profile));
    expect(await screen.findByRole('group', { name: 'Update password' })).toBeTruthy();
    expect(screen.queryByRole('group', { name: 'Your details' })).toBeNull();
    expect(screen.queryByRole('link', { name: 'Your details' })).toBeNull();
});
