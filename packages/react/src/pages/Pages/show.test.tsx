// @vitest-environment jsdom
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, expect, it, vi } from 'vitest';
import Show from '@/pages/Pages/Show';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

type Props = Parameters<typeof Show>[0];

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

it("holds a one-card form's Save in the card's footer, and in the bar of a phone", async () => {
    const width = vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1280);
    const saveIn = (place: string) => screen.getByRole('button', { name: 'Save changes' }).closest(place);
    render(<Show {...settings} />);
    expect(saveIn('[data-slot="card-footer"]')).toBeTruthy();
    expect(saveIn('[data-sticky-action-bar]')).toBeNull();
    cleanup();
    width.mockReturnValue(390);
    render(<Show {...settings} />);
    expect(saveIn('[data-slot="card-footer"]')).toBeNull();
    expect(saveIn('[data-sticky-action-bar]')).toBeTruthy();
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
    const page = usePage();
    vi.mocked(usePage).mockReturnValue({
        ...page,
        props: { ...page.props, auth: { user: { id: 1, name: 'Linh Tran', email: 'linh@example.com' } } },
    } as unknown as ReturnType<typeof usePage>);
    render(<Show {...profile} />);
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
