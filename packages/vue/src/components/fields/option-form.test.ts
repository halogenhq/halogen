// @vitest-environment jsdom
import type { OptionForm } from '@halogenhq/core';
import { http } from '@inertiajs/vue3';
import { screen, waitFor } from '@testing-library/vue';
import { cleanup, draw } from '@/test/draw';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { Fragment, h, type VNodeChild } from 'vue';
import OptionFormDialog from '@/components/fields/option-form.vue';

// The form renderer stands in as a record of what the modal gives it, which its file fields upload with.
const rendered = vi.hoisted(() => vi.fn((_props: Record<string, unknown>): VNodeChild => null));
vi.mock('@/components/form/form-renderer.vue', () => ({
    default: Object.assign((props: Record<string, unknown>) => rendered({ ...props }), {
        props: ['store', 'resourceUrl', 'recordKey', 'optionLabels', 'files'],
    }),
}));

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    rendered.mockClear();
});

const venue: OptionForm = {
    heading: 'Edit venue',
    resource: 'venues',
    resourceUrl: '/admin/venues',
    form: { columns: { sm: 2 }, components: [] },
    record: { name: 'Toong Hub', photos: ['venues/hub.jpg'] },
    recordKey: 'toong-hub',
    optionLabels: { city_id: 'Hanoi' },
    fileUrls: { photos: { 'venues/hub.jpg': '/storage/venues/hub.jpg' } },
    downloadUrls: {},
};

describe('OptionFormDialog', () => {
    it("gives the related resource's form what its uploads and choices need", async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify(venue) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        draw(() =>
            h(OptionFormDialog, {
                url: '/admin/meetups/fields/venue_id/option-form/7',
                title: 'Venue',
                onSaved: () => {},
                onClosed: () => {},
            }),
        );
        await waitFor(() => expect(rendered).toHaveBeenCalled());
        expect(screen.getByRole('heading', { name: 'Edit venue' })).toBeTruthy();
        expect(rendered.mock.lastCall?.[0]).toMatchObject({
            resourceUrl: '/admin/venues',
            recordKey: 'toong-hub',
            optionLabels: { city_id: 'Hanoi' },
            files: { target: { resource: 'venues', record: 'toong-hub' }, urls: venue.fileUrls },
        });
    });

    it("keeps its form out of the page's form, which would otherwise submit it natively", async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify(venue) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        draw(() =>
            h('form', { 'aria-label': 'Post' }, [
                h(OptionFormDialog, {
                    url: '/admin/posts/fields/tags/option-form',
                    title: 'Tag',
                    onSaved: () => {},
                    onClosed: () => {},
                }),
            ]),
        );
        await waitFor(() => expect(rendered).toHaveBeenCalled());
        expect(screen.getByRole('dialog').querySelector('form')).not.toBeNull();
        expect(document.querySelector('form form')).toBeNull();
    });

    it('waits for its form on its heading, then moves to the first empty field', async () => {
        rendered.mockImplementation(() => h(Fragment, [h('input', { id: 'name' }), h('input', { id: 'slug' })]));
        const field = (name: string) => ({ component: 'TextInput' as const, name, label: name, required: true });
        const tag = {
            ...venue,
            heading: 'Create tag',
            record: null,
            form: { columns: {}, components: [field('name'), field('slug')] },
        };
        let answer = () => {};
        const held = new Promise<void>((resolve) => (answer = resolve));
        const request = async () => {
            await held;
            return { data: JSON.stringify(tag) };
        };
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        draw(() =>
            h(OptionFormDialog, {
                url: '/admin/posts/fields/tags/option-form',
                title: 'Create tag',
                draft: { name: 'Rust' },
                onSaved: () => {},
                onClosed: () => {},
            }),
        );
        await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Create tag' })));
        answer();
        await waitFor(() => expect(document.activeElement?.id).toBe('slug'));
    });
});
