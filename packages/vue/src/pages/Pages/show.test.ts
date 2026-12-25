// @vitest-environment jsdom
import type { PagesShowProps } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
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

it("lists a profile's sections, the panel's own among them, and holds each form's button in its card", async () => {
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
    const cardOf = (button: string) => screen.getByRole('button', { name: button }).closest('[data-halogen-card]');
    expect(cardOf('Save changes')?.textContent).toContain('About you');
    expect(cardOf('Save')).not.toBe(cardOf('Save changes'));
});

it("holds an aside profile's Save in a bar of its form, and shows the person's initials for a portrait", async () => {
    const components = [
        { component: 'Section', heading: 'Account', aside: true, children: settings.page.form.components },
        {
            component: 'Section',
            heading: 'About you',
            aside: true,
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
    const save = screen.getByRole('button', { name: 'Save changes' });
    expect(save.closest('form')!.contains(save.closest('[data-sticky-action-bar]'))).toBe(true);
    expect(save.closest('form')).not.toBe(screen.getByRole('button', { name: 'Save' }).closest('form'));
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
