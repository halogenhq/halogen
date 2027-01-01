// @vitest-environment jsdom
import type { Action, UploadTarget } from '@halogenhq/core';
import type { RunOptions } from '@halogenhq/core/action-run';
import type { UploadOwner } from '@halogenhq/core/upload';
import { fireEvent, screen, waitFor } from '@testing-library/vue';
import { defineComponent, h } from 'vue';
import { cleanup, render } from '@/test/draw';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { useActionRunner } from '@/components/actions/action-runner';

// What the modal's form hands its file fields to upload for.
const targets = vi.fn();
// Where its selects ask for their options.
const optionsUrls = vi.fn();

vi.mock('@/components/form/form-renderer.vue', () => ({
    default: defineComponent({
        props: ['files', 'optionsUrl'],
        setup: ({ files, optionsUrl }: { files?: { target: UploadTarget }; optionsUrl?: string }) => {
            targets(files?.target);
            optionsUrls(optionsUrl);
            return () => null;
        },
    }),
}));

afterEach(() => {
    cleanup();
    targets.mockClear();
    optionsUrls.mockClear();
});

const uploadSlides: Action = {
    name: 'upload-slides',
    label: 'Upload slides',
    requiresConfirmation: false,
    schema: [{ component: 'TextInput', name: 'note', label: 'Note', required: false }],
};

async function open(resourceUrl: string, url: string, uploads?: UploadOwner, options?: RunOptions) {
    const Runner = defineComponent(() => {
        const runner = useActionRunner(() => ({ slug: 'meetups', resourceUrl, uploads }));
        return () => [
            h(
                'button',
                {
                    type: 'button',
                    onClick: (event: MouseEvent) =>
                        runner.run(uploadSlides, url, event.currentTarget as HTMLElement, options),
                },
                'Run',
            ),
            h(runner.modal),
        ];
    });
    await render(() => h(Runner));
    await fireEvent.click(screen.getByRole('button', { name: 'Run' }));
    await vi.dynamicImportSettled();
    await waitFor(() => expect(targets).toHaveBeenCalled());
    return targets.mock.lastCall?.[0] as UploadTarget | undefined;
}

describe("an action's modal uploads", () => {
    it("for its resource's action, on the record that the run names", async () => {
        const target = await open(
            '/admin/meetups',
            '/admin/meetups/7/actions/upload-slides',
            { resource: 'meetups' },
            { key: '7' },
        );
        expect(target).toEqual({ resource: 'meetups', action: 'upload-slides', record: '7' });
    });

    it('for an action of the resource that runs on no record', async () => {
        const target = await open('/admin/meetups', '/admin/meetups/actions/upload-slides', { resource: 'meetups' });
        expect(target).toEqual({ resource: 'meetups', action: 'upload-slides' });
    });

    it("for a schema page's header action", async () => {
        const target = await open('/admin/profile', '/admin/profile/actions/upload-slides', { page: 'profile' });
        expect(target).toEqual({ page: 'profile', action: 'upload-slides' });
    });

    it('for nothing when the runner names no owner, as a relation manager does', async () => {
        const target = await open(
            '/admin/meetups/7/relations/talks',
            '/admin/meetups/7/relations/talks/3/actions/upload-slides',
            undefined,
            {
                key: '3',
            },
        );
        expect(target).toBeUndefined();
    });
});

it("asks for the options of a modal's selects at the action's own URL", async () => {
    await open('/admin/meetups', '/admin/meetups/bulk-actions/upload-slides', { resource: 'meetups' });
    expect(optionsUrls.mock.lastCall?.[0]).toBe('/admin/meetups/bulk-actions/upload-slides');
});
