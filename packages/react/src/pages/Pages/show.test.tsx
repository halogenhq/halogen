// @vitest-environment jsdom
import { router } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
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

it("asks which value to keep when another save overtook the page's, and saves the choice on its version", async () => {
    const patch = vi.spyOn(router, 'patch').mockImplementation(() => {});
    render(<Show {...settings} />);
    fireEvent.change(await screen.findByRole('textbox', { name: 'Site name' }), { target: { value: 'The Anvil' } });
    fireEvent.click(screen.getByRole('button', { name: 'Save changes' }));
    const [, sent, options] = patch.mock.calls[0];
    expect(sent).toEqual({ site_name: 'The Anvil', version: 'v1' });

    const conflict = { theirs: { site_name: 'The Kiln' }, version: 'v2' };
    await act(async () => options?.onSuccess?.({ props: {}, flash: { conflict } } as never, undefined as never));
    expect(await screen.findByRole('alertdialog', { name: 'Someone else saved changes first' })).toBeTruthy();
    fireEvent.click(screen.getByRole('radio', { name: 'Take theirs' }));
    fireEvent.click(screen.getByRole('button', { name: 'Save' }));
    await vi.waitFor(() => expect(patch).toHaveBeenCalledTimes(2));
    expect(patch.mock.calls[1][1]).toEqual({ site_name: 'The Kiln', version: 'v2' });
});
