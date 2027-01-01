// @vitest-environment jsdom
import type { Action, ActionItem, RecordActionState, Resource } from '@halogenhq/core';
import type { RunOptions } from '@halogenhq/core/action-run';
import { router } from '@inertiajs/vue3';
import { checkPattern, settle } from '@ui-sdk/core/testing';
import { fireEvent, screen } from '@testing-library/vue';
import { defineComponent, h } from 'vue';
import { cleanup, render } from '@/test/draw';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { chunks } from '@/components/actions/action-chunks';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { RecordActions } from '@/components/actions/record-actions';
import { toast } from '@/lib/toast';

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(),
}));

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.mocked(toast).mockClear();
    window.history.replaceState({}, '', '/');
});

const archive: Action = { name: 'archive', label: 'Archive', requiresConfirmation: false };
const publish: Action = { name: 'publish', label: 'Publish', requiresConfirmation: true };
const changeAuthor: Action = {
    name: 'change-author',
    label: 'Change author',
    requiresConfirmation: false,
    schema: [{ component: 'TextInput', name: 'reason', label: 'Reason', required: true }],
    modalHeading: 'Hand the post over',
    modalDescription: 'The new author can edit it.',
    modalSubmitActionLabel: 'Change author',
    slideOver: true,
};
const edit: Action = { name: 'edit', label: 'Edit', requiresConfirmation: false, icon: 'pencil' };
const destroy: Action = {
    name: 'delete',
    label: 'Delete',
    requiresConfirmation: true,
    color: 'danger',
    icon: 'trash',
};
const resource = {
    slug: 'posts',
    modelLabel: 'post',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
} as Resource;
const stateOf = ({ run, running }: ActionRunner) => ({ run, running: running.value });

async function renderActions(
    items: ActionItem[],
    states: Record<string, RecordActionState>,
    tableProp?: string,
    defaults?: RunOptions,
) {
    const Row = defineComponent(() => {
        const runner = useActionRunner(() => ({ slug: 'posts', resourceUrl: '/admin/posts', defaults }));
        return () => [
            h(RecordActions, {
                items,
                states,
                resource,
                record: { id: 1, title: 'Hello' },
                recordUrl: '/admin/posts/1',
                runner: stateOf(runner),
                view: 'link',
                tableProp,
            }),
            h(runner.modal),
        ];
    });
    await render(() => h(Row));
}

async function openMenu(trigger: HTMLElement) {
    await fireEvent.click(trigger);
}

describe('ActionTrigger', () => {
    it('shows the label of an action without an icon at every width, with no tooltip to stand for it', async () => {
        await render(() =>
            h(ActionTrigger, {
                action: { ...publish, labeledFrom: '4xl' },
                state: {},
                view: 'link',
                running: false,
                onRun: () => {},
            }),
        );
        const trigger = screen.getByRole('button', { name: 'Publish' });
        expect(trigger.textContent).toBe('Publish');
        expect(trigger.hasAttribute('aria-label')).toBe(false);
        expect(trigger.querySelector('svg')).toBeNull();
    });
});

describe("the actions' menus and modals as WAI-ARIA's patterns", () => {
    async function check(label: string, role: 'menu' | 'dialog' | 'alertdialog') {
        await fireEvent.click(screen.getByRole('button', { name: label }));
        await screen.findByRole(role);
        await settle();
        await checkPattern(document.body, role);
    }

    it("builds a group's menu", async () => {
        // The check activates an item.
        vi.spyOn(router, 'post').mockImplementation(() => {});
        await renderActions([{ group: [archive, edit] }], {
            archive: {},
            edit: { url: 'https://app.test/admin/posts/1/edit' },
        });
        await check('Open actions', 'menu');
    });

    it('builds a confirmation as an alert dialog that its description describes', async () => {
        vi.spyOn(router, 'post').mockImplementation(() => {});
        await renderActions([{ ...publish, modalDescription: 'Readers see it at once.' }], { publish: {} });
        await check('Publish', 'alertdialog');
    });

    it('builds a confirmation without a description as an alert dialog', async () => {
        vi.spyOn(router, 'post').mockImplementation(() => {});
        await renderActions([publish], { publish: {} });
        await check('Publish', 'alertdialog');
    });

    it('builds the confirmation of a danger action, which opens on its heading', async () => {
        vi.spyOn(router, 'post').mockImplementation(() => {});
        await renderActions([destroy], { delete: {} });
        await check('Delete', 'alertdialog');
    });

    it("builds an action's form as a modal dialog, and as a slide-over", async () => {
        await renderActions([{ ...changeAuthor, slideOver: false }], { 'change-author': {} });
        await check('Change author', 'dialog');
        cleanup();

        await renderActions([changeAuthor], { 'change-author': {} });
        await check('Change author', 'dialog');
    });
});

describe("A modal's code", () => {
    it.each(['pointerDown', 'focus'] as const)('starts with the %s on its trigger, before the click', async (event) => {
        const confirmation = vi.spyOn(chunks, 'confirmation');
        await renderActions([publish], { publish: {} });
        expect(confirmation).not.toHaveBeenCalled();
        await fireEvent[event](screen.getByRole('button', { name: 'Publish' }));
        expect(confirmation).toHaveBeenCalledTimes(1);
        expect(screen.queryByRole('alertdialog')).toBeNull();
    });

    it('starts as the focus reaches its item in a menu', async () => {
        const confirmation = vi.spyOn(chunks, 'confirmation');
        await renderActions([{ group: [archive, publish] }], { archive: {}, publish: {} });
        await openMenu(screen.getByRole('button', { name: 'Open actions' }));
        await fireEvent.focus(await screen.findByRole('menuitem', { name: 'Publish' }));
        expect(confirmation).toHaveBeenCalled();
    });
});
