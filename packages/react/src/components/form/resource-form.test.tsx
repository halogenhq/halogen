// @vitest-environment jsdom
import type { Component, Resource } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ResourceForm } from '@/components/form/resource-form';
import { english } from '@/test/catalog';

const renders = vi.hoisted(() => ({ form: 0 }));

vi.mock('@/components/form/form-renderer', async (original) => {
    const actual = await original<typeof import('@/components/form/form-renderer')>();
    return {
        ...actual,
        FormRenderer: (props: Parameters<typeof actual.FormRenderer>[0]) => {
            renders.form++;
            return actual.FormRenderer(props);
        },
    };
});

// The wizard writes its step to the URL.
beforeEach(() => {
    vi.spyOn(router, 'replace').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

// Waits for the wizard's chunk.
const next = () => screen.findByRole('button', { name: 'Next' }, { timeout: 3000 });

const text = (name: string, label: string) => ({ component: 'TextInput', name, label, required: true });

const wizard = [
    {
        component: 'Wizard',
        children: [
            { component: 'Step', key: 'issue', label: 'Issue', children: [text('title', 'Title')] },
            { component: 'Step', key: 'cover', label: 'Cover', children: [text('cover_line', 'Cover line')] },
        ],
    },
] as Component[];

function issues(locked: boolean) {
    return {
        slug: 'issues',
        modelLabel: 'issue',
        recordRouteKeyName: 'id',
        recordTitleAttribute: 'title',
        form: { columns: {}, components: wizard, locked },
        table: {},
    } as unknown as Resource;
}

describe('ResourceForm', () => {
    it.each([
        ['a form of fields, whose card its bar ends with', [text('title', 'Title')], true],
        [
            'a form that takes the page, as its bar does',
            [{ component: 'RichEditor', name: 'body', label: 'Body' }],
            false,
        ],
    ])('draws %s', (_, components, narrow) => {
        const resource = { ...issues(false), formActionsAreSticky: true } as Resource;
        resource.form = { ...resource.form, components: components as Component[] };
        const { container } = render(<ResourceForm resource={resource} />);
        const bar = container.querySelector('[data-sticky-action-bar] > *')!;
        expect(bar.className.includes('--form-width')).toBe(narrow);
    });

    it.each([
        ["one card in the card's footer", [text('title', 'Title')], true],
        [
            'several cards under them',
            [text('title', 'Title'), { component: 'Section', heading: 'Cover', children: [text('line', 'Line')] }],
            false,
        ],
    ])('keeps the buttons at the end of %s, once the resource takes them off the window', (_, components, inCard) => {
        const resource = issues(false);
        resource.form = { ...resource.form, components: components as Component[] };
        render(<ResourceForm resource={resource} />);
        const button = screen.getByRole('button', { name: 'Create' });
        expect(!!button.closest('[data-slot="card-footer"]')).toBe(inCard);
        expect(button.closest('[data-sticky-action-bar]')).toBeNull();
    });

    it("moves a locked record's wizard between steps without asking the server to validate (B2)", async () => {
        const fetch = vi.spyOn(globalThis, 'fetch');
        render(<ResourceForm resource={issues(true)} record={{ id: 1, title: 'Spring' }} />);
        const button = await next();
        await act(async () => fireEvent.click(button));
        expect(await screen.findByRole('textbox', { name: 'Cover line' })).not.toBeNull();
        expect(fetch).not.toHaveBeenCalled();
    });

    it("validates an unlocked record's step on the server before it moves on", async () => {
        const fetch = vi
            .spyOn(globalThis, 'fetch')
            .mockResolvedValue(
                new Response(null, { status: 204, headers: { Precognition: 'true', 'Precognition-Success': 'true' } }),
            );
        render(<ResourceForm resource={issues(false)} record={{ id: 1, title: 'Spring' }} />);
        const button = await next();
        await act(async () => fireEvent.click(button));
        await vi.waitFor(() => expect(fetch).toHaveBeenCalled());
    });

    it("takes what the step's after_validation set before it opens the next step", async () => {
        const patch = encodeURIComponent(JSON.stringify({ state: { cover_line: 'Spring, in full' } }));
        vi.spyOn(globalThis, 'fetch').mockResolvedValue(
            new Response(null, {
                status: 204,
                headers: { Precognition: 'true', 'Precognition-Success': 'true', 'Halogen-Form-State': patch },
            }),
        );
        render(<ResourceForm resource={issues(false)} record={{ id: 1, title: 'Spring' }} />);
        const button = await next();
        await act(async () => fireEvent.click(button));
        const cover = await screen.findByRole('textbox', { name: 'Cover line' });
        expect((cover as HTMLInputElement).value).toBe('Spring, in full');
    });

    it("draws its buttons at the fields' height in every density", async () => {
        render(<ResourceForm resource={issues(false)} record={{ id: 1, title: 'Spring' }} />);
        const control = (name: string) => screen.getByRole(name === 'Cancel' ? 'link' : 'button', { name });
        await next();
        for (const name of ['Next', 'Cancel']) expect(control(name).className.split(' ')).toContain('h-8');
    });

    it('draws its form again for the letter that leaves it unsaved, and for none after it', () => {
        const posts = { ...issues(false), form: { columns: {}, components: [text('title', 'Title')] } };
        render(<ResourceForm resource={posts as Resource} record={{ id: 1, title: 'Spring' }} />);
        const title = screen.getByRole('textbox', { name: 'Title' });
        const type = (value: string) => {
            renders.form = 0;
            fireEvent.change(title, { target: { value } });
            return renders.form;
        };
        expect(type('Spring i')).toBe(1);
        expect(type('Spring is')).toBe(0);
        expect(type('Spring iss')).toBe(0);
        expect((title as HTMLInputElement).value).toBe('Spring iss');
    });

    it('forgets a discarded draft again when a later page brings it back', async () => {
        const key = 'halogen:posts:1';
        const draft = { version: null, values: { title: 'Spring, rewritten' } };
        const remembered = new Map<string, unknown>([[key, draft]]);
        vi.spyOn(router, 'remember').mockImplementation((data, name = 'default') => void remembered.set(name, data));
        vi.spyOn(router, 'restore').mockImplementation((name = 'default') => remembered.get(name) as never);
        const posts = {
            slug: 'posts',
            modelLabel: 'post',
            recordRouteKeyName: 'id',
            recordTitleAttribute: 'title',
            form: { columns: {}, components: [text('title', 'Title')] },
            table: {},
        } as unknown as Resource;
        render(<ResourceForm resource={posts} record={{ id: 1, title: 'Spring' }} />);
        const title = () => screen.getByRole('textbox', { name: 'Title' }) as HTMLInputElement;
        expect(title().value).toBe('Spring, rewritten');

        await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Discard changes' })));
        expect(title().value).toBe('Spring');
        expect(remembered.get(key)).toBeNull();

        // A reload that left before the discard lands after it, with the history's state as it read it.
        remembered.set(key, draft);
        act(() => void document.dispatchEvent(new CustomEvent('inertia:success', { detail: { page: {} } })));
        expect(remembered.get(key)).toBeNull();
        expect(title().value).toBe('Spring');
    });

    it("writes the content locale that it switches to into the page's address, without a request", async () => {
        vi.mocked(usePage).mockReturnValue({
            url: '/admin/products/7/edit?tab=seo',
            props: { panel: { locale: 'en', catalogUrl: english }, auth: { user: null } },
        } as unknown as ReturnType<typeof usePage>);
        const locales = {
            available: [
                { code: 'en', label: 'English' },
                { code: 'vi', label: 'Vietnamese' },
            ],
            active: 'en',
        };
        const products = {
            slug: 'products',
            modelLabel: 'product',
            recordRouteKeyName: 'id',
            recordTitleAttribute: 'name',
            form: { columns: {}, components: [{ ...text('summary', 'Summary'), translatable: true }], locales },
            table: {},
        } as unknown as Resource;
        render(<ResourceForm resource={products} record={{ id: 7, summary: { en: 'Linen', vi: 'Vải lanh' } }} />);
        fireEvent.click(await screen.findByRole('button', { name: 'Vietnamese' }));
        expect((screen.getByRole('textbox', { name: /Summary/ }) as HTMLInputElement).value).toBe('Vải lanh');
        expect(router.replace).toHaveBeenCalledExactlyOnceWith({
            url: '/admin/products/7/edit?tab=seo&locale=vi',
            preserveScroll: true,
            preserveState: true,
        });
    });

    it('saves with what a save button sets, which it offers until the form holds it', async () => {
        const patch = vi.spyOn(router, 'patch').mockImplementation(() => {});
        const resource = {
            ...issues(false),
            form: {
                columns: {},
                components: [
                    text('title', 'Title'),
                    {
                        component: 'Select',
                        name: 'stage',
                        label: 'Stage',
                        options: [
                            { value: 'draft', label: 'Draft' },
                            { value: 'published', label: 'Published' },
                        ],
                    },
                ],
                saveButtons: [
                    { name: 'publish', label: 'Publish', values: { stage: 'published' } },
                    { name: 'withdraw', label: 'Withdraw', values: { stage: 'draft' } },
                ],
            },
        } as unknown as Resource;
        render(<ResourceForm resource={resource} record={{ id: 1, title: 'Spring', stage: 'draft' }} />);
        const names = () => screen.getAllByRole('button').map((button) => button.textContent.trim());
        expect(names().slice(-2)).toEqual(['Save changes', 'Publish']);
        const publish = screen.getByRole('button', { name: 'Publish' });
        // Enter submits with the form's own save.
        expect((publish as HTMLButtonElement).type).toBe('button');
        fireEvent.click(publish);
        await vi.waitFor(() => expect(patch).toHaveBeenCalledOnce());
        const [url, data] = patch.mock.calls[0];
        expect(url).toMatch(/\?_button=publish$/);
        expect(data).toMatchObject({ title: 'Spring', stage: 'draft' });
    });
});
