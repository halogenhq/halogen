// @vitest-environment jsdom
import type { AnyComponent, Resource } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { ResourceForm } from '@/components/form/resource-form';

// The wizard writes its step to the URL.
beforeEach(() => {
    vi.spyOn(router, 'replace').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

/** The Next button, once the wizard's chunk has loaded. */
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
] as AnyComponent[];

/** An issue resource whose edit form is a wizard, locked or not. */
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
        for (const name of ['Next', 'Cancel']) expect(control(name).className.split(' ')).toContain('h-control');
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
        const { rerender } = render(<ResourceForm resource={posts} record={{ id: 1, title: 'Spring' }} />);
        const title = () => screen.getByRole('textbox', { name: 'Title' }) as HTMLInputElement;
        expect(title().value).toBe('Spring, rewritten');

        await act(async () => fireEvent.click(screen.getByRole('button', { name: 'Discard' })));
        expect(title().value).toBe('Spring');
        expect(remembered.get(key)).toBeNull();

        // A reload that left before the discard lands after it, with the history's state as it read it.
        remembered.set(key, draft);
        vi.mocked(usePage).mockReturnValue({ ...usePage(), url: '/admin/posts/1/edit' });
        rerender(<ResourceForm resource={posts} record={{ id: 1, title: 'Spring' }} />);
        expect(remembered.get(key)).toBeNull();
        expect(title().value).toBe('Spring');
    });
});
