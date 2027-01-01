// @vitest-environment jsdom
import type { Action, ActionItem, RecordActionState, Resource } from '@halogenhq/core';
import type { RunOptions } from '@halogenhq/core/action-run';
import { router, usePage } from '@inertiajs/react';
import { checkPattern, settle } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { chunks } from '@/components/actions/action-chunks';
import { useActionRunner } from '@/components/actions/action-runner';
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
    vi.mocked(usePage).mockReset();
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
function renderActions(
    items: ActionItem[],
    states: Record<string, RecordActionState>,
    tableProp?: string,
    defaults?: RunOptions,
) {
    function Row() {
        const runner = useActionRunner({ slug: 'posts', resourceUrl: '/admin/posts', defaults });
        return (
            <>
                <RecordActions
                    items={items}
                    states={states}
                    resource={resource}
                    record={{ id: 1, title: 'Hello' }}
                    recordUrl="/admin/posts/1"
                    runner={runner}
                    view="link"
                    tableProp={tableProp}
                />
                {runner.modal}
            </>
        );
    }
    render(<Row />);
}

async function openMenu(trigger: HTMLElement) {
    await act(async () => {
        fireEvent.click(trigger);
    });
}

describe('ActionTrigger', () => {
    it('shows the label of an action without an icon at every width, with no tooltip to stand for it', () => {
        render(
            <ActionTrigger
                action={{ ...publish, labeledFrom: '4xl' }}
                state={{}}
                view="link"
                running={false}
                onRun={() => {}}
            />,
        );
        const trigger = screen.getByRole('button', { name: 'Publish' });
        expect(trigger.textContent).toBe('Publish');
        expect(trigger.hasAttribute('aria-label')).toBe(false);
        expect(trigger.querySelector('svg')).toBeNull();
    });
});

describe("the actions' menus and modals as WAI-ARIA's patterns", () => {
    async function check(label: string, role: 'menu' | 'dialog' | 'alertdialog') {
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: label }));
        });
        await screen.findByRole(role);
        await act(settle);
        await act(async () => {
            await checkPattern(document.body, role);
        });
    }

    it("builds a group's menu", async () => {
        // The check activates an item.
        vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([{ group: [archive, edit] }], {
            archive: {},
            edit: { url: 'https://app.test/admin/posts/1/edit' },
        });
        await check('Open actions', 'menu');
    });

    it('builds a confirmation as an alert dialog that its description describes', async () => {
        vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([{ ...publish, modalDescription: 'Readers see it at once.' }], { publish: {} });
        await check('Publish', 'alertdialog');
    });

    it('builds a confirmation without a description as an alert dialog', async () => {
        vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([publish], { publish: {} });
        await check('Publish', 'alertdialog');
    });

    it('builds the confirmation of a danger action, which opens on its heading', async () => {
        vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([destroy], { delete: {} });
        await check('Delete', 'alertdialog');
    });

    it("builds an action's form as a modal dialog, and as a slide-over", async () => {
        renderActions([{ ...changeAuthor, slideOver: false }], { 'change-author': {} });
        await check('Change author', 'dialog');
        cleanup();

        renderActions([changeAuthor], { 'change-author': {} });
        await check('Change author', 'dialog');
    });
});

describe("A modal's code", () => {
    it.each(['pointerDown', 'focus'] as const)('starts with the %s on its trigger, before the click', (event) => {
        const confirmation = vi.spyOn(chunks, 'confirmation');
        renderActions([publish], { publish: {} });
        expect(confirmation).not.toHaveBeenCalled();
        fireEvent[event](screen.getByRole('button', { name: 'Publish' }));
        expect(confirmation).toHaveBeenCalledTimes(1);
        expect(screen.queryByRole('alertdialog')).toBeNull();
    });

    it('starts as the focus reaches its item in a menu', async () => {
        const confirmation = vi.spyOn(chunks, 'confirmation');
        renderActions([{ group: [archive, publish] }], { archive: {}, publish: {} });
        await openMenu(screen.getByRole('button', { name: 'Open actions' }));
        fireEvent.focus(await screen.findByRole('menuitem', { name: 'Publish' }));
        expect(confirmation).toHaveBeenCalled();
    });
});
