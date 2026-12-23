// @vitest-environment jsdom
import type { Action, ActionItem, ActionView, Color, RecordActionState, Resource } from '@halogenhq/core';
import type { RunOptions } from '@halogenhq/core/action-run';
import { http, router, usePage } from '@inertiajs/react';
import { checkPattern, settle } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { chunks } from '@/components/actions/action-chunks';
import { ActionGroupMenu } from '@/components/actions/action-group-menu';
import { useActionRunner } from '@/components/actions/action-runner';
import { ActionTrigger } from '@/components/actions/action-trigger';
import { RecordActions, RowActions, rowSlots } from '@/components/actions/record-actions';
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
const openOriginal: Action = {
    name: 'open-original',
    label: 'Open original',
    requiresConfirmation: false,
    openUrlInNewTab: true,
};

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

describe('rowSlots', () => {
    const feature: Action = { name: 'feature', label: 'Feature', requiresConfirmation: false };
    const view: Action = { name: 'view', label: 'View', requiresConfirmation: false };

    it('shows the first action that is no danger and no page the row opens inline, and the rest in a menu', () => {
        expect(rowSlots([edit, feature, archive, destroy], true)).toEqual({
            primary: feature,
            menu: { group: [edit, archive, destroy] },
        });
        expect(rowSlots([destroy], true)).toEqual({ menu: { group: [destroy] } });
    });

    it('shows the built-in Edit inline in a table whose rows open nothing', () => {
        expect(rowSlots([edit, destroy], false).primary).toBe(edit);
        expect(rowSlots([view, edit], true).primary).toBeUndefined();
    });

    it('keeps a single group as the menu, and shows joined buttons inline', () => {
        const group = { group: [edit, destroy], label: 'More' };
        const joined = { group: [archive, feature], buttonGroup: true };
        expect(rowSlots([group], true)).toEqual({ menu: group });
        expect(rowSlots([joined, group], true)).toEqual({ primary: joined, menu: group });
    });
});

describe('RowActions', () => {
    function renderRow(states: Record<string, RecordActionState>, selected: string[] = []) {
        const items: ActionItem[] = [publish, edit, destroy];
        function Row() {
            const runner = useActionRunner({ slug: 'posts', resourceUrl: '/admin/posts' });
            return (
                <>
                    <RowActions
                        items={items}
                        states={states}
                        resource={resource}
                        record={{ id: 1, title: 'Hello' }}
                        recordUrl="/admin/posts/1"
                        runner={runner}
                        view="link"
                        slots={rowSlots(items, true)}
                        reserved={{ primary: true, menu: true }}
                        selected={{ isEmpty: selected.length === 0, keys: () => selected }}
                    />
                    {runner.modal}
                </>
            );
        }
        render(<Row />);
    }

    it('keeps the room of an action that the row leaves out, which another row shows', () => {
        renderRow({ edit: {}, delete: {} });
        expect(screen.queryByRole('button', { name: 'Publish' })).toBeNull();
        expect(document.querySelector('.invisible[aria-hidden]')?.textContent).toBe('Publish');
        expect(screen.getByRole('button', { name: 'Open actions for Hello' })).not.toBeNull();
    });

    // A card's first line is a line of text: its joined buttons and its menu keep that high, as one trigger does.
    it("keeps a card's joined buttons and menu a line high, with their targets in their hit areas", () => {
        const items: ActionItem[] = [{ group: [archive, { ...publish, icon: 'send' }], buttonGroup: true }, destroy];
        function Card() {
            const runner = useActionRunner({ slug: 'posts', resourceUrl: '/admin/posts' });
            return (
                <RowActions
                    items={items}
                    states={{ archive: {}, publish: {}, delete: {} }}
                    resource={resource}
                    record={{ id: 1, title: 'Hello' }}
                    recordUrl="/admin/posts/1"
                    runner={runner}
                    view="link"
                    slots={rowSlots(items, true)}
                    reserved={{ primary: true, menu: true }}
                    inline
                />
            );
        }
        render(<Card />);
        for (const name of ['Archive', 'Publish', 'Open actions for Hello']) {
            const classes = screen.getByRole('button', { name }).className.split(' ');
            expect(classes).toEqual(expect.arrayContaining(['relative', 'hit-area']));
            expect(classes).not.toEqual(expect.arrayContaining(['h-7']));
            expect(classes).not.toEqual(expect.arrayContaining(['size-7']));
        }
        expect(screen.getByRole('button', { name: 'Archive' }).className.split(' ')).toContain('h-6');
        expect(screen.getByRole('button', { name: 'Open actions for Hello' }).className.split(' ')).toContain('size-6');
        // P72: in the line-high box, the text and the glyphs stay a row's, which the registry's extra small sizes shrink.
        for (const name of ['Archive', 'Publish', 'Open actions for Hello']) {
            const classes = screen.getByRole('button', { name }).className.split(' ');
            expect(classes).not.toContain('text-xs');
            expect(classes.filter((each) => each.endsWith(':size-3'))).toEqual([]);
        }
    });

    it("posts the table's selection in the input of an action that reads it, and waits for one", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const copy: Action = { ...archive, name: 'copy', label: 'Copy', selectedRecordsField: 'posts' };
        function Row({ selected }: { selected: string[] }) {
            const runner = useActionRunner({ slug: 'posts', resourceUrl: '/admin/posts' });
            return (
                <RowActions
                    items={[copy]}
                    states={{ copy: {} }}
                    resource={resource}
                    record={{ id: 1, title: 'Hello' }}
                    recordUrl="/admin/posts/1"
                    runner={runner}
                    view="link"
                    slots={rowSlots([copy], true)}
                    reserved={{ primary: true, menu: false }}
                    selected={{ isEmpty: selected.length === 0, keys: () => selected }}
                />
            );
        }
        const { rerender } = render(<Row selected={[]} />);
        expect(screen.getByRole('button', { name: 'Copy' }).getAttribute('aria-disabled')).toBe('true');
        rerender(<Row selected={['2', '3']} />);
        fireEvent.click(screen.getByRole('button', { name: 'Copy' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/1/actions/copy', { posts: ['2', '3'] }, expect.anything());
    });
});

describe('RecordActions', () => {
    it('shows only the actions that the record has a state for', () => {
        renderActions([archive, publish], { publish: {} });
        expect(screen.queryByRole('button', { name: 'Archive' })).toBeNull();
        expect(screen.getByRole('button', { name: 'Publish' })).not.toBeNull();
    });

    it('runs an action without a modal at once, under the record', () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([archive], { archive: {} });
        fireEvent.click(screen.getByRole('button', { name: 'Archive' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/1/actions/archive',
            {},
            expect.objectContaining({ invalidateCacheTags: 'halogen:posts', preserveScroll: true }),
        );
    });

    it('keeps the label in place under the spinner while the action runs', () => {
        vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([archive], { archive: {} });
        const trigger = screen.getByRole('button', { name: 'Archive' });
        fireEvent.click(trigger);
        expect(trigger.getAttribute('aria-busy')).toBe('true');
        expect(trigger.textContent).toBe('Archive');
        expect(trigger.querySelector('svg')!.classList).toContain('absolute');
    });

    it('asks to confirm by naming the record, with its button on the action, before it runs', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([publish], { publish: {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Publish' }));
        });
        const dialog = await screen.findByRole('alertdialog', { name: 'Publish “Hello”' });
        const submit = within(dialog).getByRole('button', { name: 'Publish' });
        await waitFor(() => expect(document.activeElement).toBe(submit));
        expect(post).not.toHaveBeenCalled();
        fireEvent.click(submit);
        expect(post).toHaveBeenCalledWith('/admin/posts/1/actions/publish', {}, expect.anything());
    });

    it('sends the version the row showed with an action that requires it, after its confirmation', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([{ ...publish, requiresVersion: true }], { publish: { version: 3 } });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Publish' }));
        });
        const dialog = await screen.findByRole('alertdialog', { name: 'Publish “Hello”' });
        fireEvent.click(within(dialog).getByRole('button', { name: 'Publish' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/1/actions/publish?version=3', {}, expect.anything());
    });

    it('shows the outcome of an optimistic action on its row at once, with the version the row showed', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const approve: Action = { name: 'approve', label: 'Approve', requiresConfirmation: false };
        renderActions([approve], { approve: { optimistic: { status: 'approved' }, version: 3 } });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Approve' }));
        });
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/1/actions/approve?version=3',
            {},
            expect.objectContaining({ invalidateCacheTags: 'halogen:posts', optimistic: expect.any(Function) }),
        );
        const { optimistic } = post.mock.calls[0][2]!;
        const records = {
            data: [
                { id: 1, status: 'pending' },
                { id: 2, status: 'pending' },
            ],
        };
        expect(optimistic!({ records } as never)).toEqual({
            records: {
                data: [
                    { id: 1, status: 'approved' },
                    { id: 2, status: 'pending' },
                ],
            },
        });
        expect(optimistic!({} as never)).toBeUndefined();
    });

    it("shows an action's own patch on its row when the row's state has none", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const approve: Action = {
            name: 'approve',
            label: 'Approve',
            requiresConfirmation: false,
            optimistic: { status: 'approved' },
        };
        renderActions([approve], { approve: {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Approve' }));
        });
        const { optimistic } = post.mock.calls[0][2]!;
        const records = { data: [{ id: 1, status: 'pending' }] };
        expect(optimistic!({ records } as never)).toEqual({ records: { data: [{ id: 1, status: 'approved' }] } });
    });

    it("shows the outcome of an optimistic action on its row in a relation manager's table", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const approve: Action = { name: 'approve', label: 'Approve', requiresConfirmation: false };
        renderActions([approve], { approve: { optimistic: { status: 'approved' } } }, 'relationManager:comments');
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Approve' }));
        });
        const { optimistic } = post.mock.calls[0][2]!;
        const table = { can: {}, records: { data: [{ id: 1, status: 'pending' }] } };
        expect(optimistic!({ 'relationManager:comments': table, records: { data: [] } } as never)).toEqual({
            'relationManager:comments': { can: {}, records: { data: [{ id: 1, status: 'approved' }] } },
        });
        expect(optimistic!({ records: { data: [{ id: 1, status: 'pending' }] } } as never)).toBeUndefined();
    });

    it("stays on the page with the policy's refusal as a toast when the server refuses an optimistic run", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const approve: Action = { name: 'approve', label: 'Approve', requiresConfirmation: false };
        renderActions([approve], { approve: { optimistic: { status: 'approved' } } });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Approve' }));
        });
        const { onHttpException } = post.mock.calls[0][2]!;
        const data = { props: { error: { status: 403, message: 'Only moderators approve.' } } };
        expect(onHttpException!({ status: 403, data } as never)).toBe(false);
        expect(toast).toHaveBeenCalledWith({
            status: 'danger',
            title: 'Forbidden',
            body: 'Only moderators approve.',
        });

        vi.mocked(toast).mockClear();
        expect(onHttpException!({ status: 401, data: '{}' } as never), 'an ended session').toBeUndefined();
        expect(toast).not.toHaveBeenCalled();
    });

    it('closes the confirmation of an optimistic action as its run starts', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([publish], { publish: { optimistic: { status: 'published' } } });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Publish' }));
        });
        const dialog = await screen.findByRole('alertdialog', { name: 'Publish “Hello”' });
        await act(async () => {
            fireEvent.click(within(dialog).getByRole('button', { name: 'Publish' }));
        });
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/1/actions/publish',
            {},
            expect.objectContaining({ optimistic: expect.any(Function) }),
        );
        await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
    });

    it('opens a slide-over with the modal heading, description, fields and submit label', async () => {
        renderActions([changeAuthor], { 'change-author': {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Change author' }));
        });
        const dialog = await screen.findByRole('dialog');
        expect(dialog.getAttribute('data-side')).toBe('right');
        expect(screen.getByText('Hand the post over')).not.toBeNull();
        expect(screen.getByText('The new author can edit it.')).not.toBeNull();
        expect(screen.getByLabelText(/Reason/)).not.toBeNull();
        expect(dialog.querySelector('button[type="submit"]')?.textContent).toBe('Change author');
    });

    it('names an icon button by its label and keeps a disabled action focusable', () => {
        renderActions([{ ...archive, view: 'iconButton', icon: 'archive' }], {
            archive: { disabled: true, tooltip: 'Archived notes stay.' },
        });
        const button = screen.getByRole('button', { name: 'Archive' });
        expect(button.textContent).toBe('');
        expect(button.getAttribute('aria-disabled')).toBe('true');
    });

    it('says why an action is disabled, as its description and in a popover that a tap opens', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([archive], { archive: { disabled: true, tooltip: 'Archived notes stay.' } });
        const button = screen.getByRole('button', { name: 'Archive' });
        expect(document.getElementById(button.getAttribute('aria-describedby')!)?.textContent).toBe(
            'Archived notes stay.',
        );
        await act(async () => {
            fireEvent.click(button);
        });
        expect(await screen.findByRole('dialog')).toHaveProperty('textContent', 'Archived notes stay.');
        expect(post).not.toHaveBeenCalled();
    });

    it('groups actions in a menu, and links a URL action', async () => {
        renderActions([archive, { group: [changeAuthor, openOriginal] }], {
            archive: {},
            'open-original': { url: 'https://example.com/hello' },
        });
        expect(screen.getAllByRole('button', { name: 'Open actions' })).toHaveLength(1);
        await openMenu(screen.getByRole('button', { name: 'Open actions' }));
        const items = await screen.findAllByRole('menuitem');
        expect(items.map((item) => item.textContent)).toEqual(['Open original']);
        expect(items[0].getAttribute('href')).toBe('https://example.com/hello');
        expect(items[0].getAttribute('target')).toBe('_blank');
        expect(items[0].getAttribute('rel')).toBe('noopener noreferrer');
    });

    it('hides a menu whose actions the record shows none of', () => {
        renderActions([archive, { group: [openOriginal], label: 'More' }], { archive: {} });
        expect(screen.queryByRole('button', { name: 'More' })).toBeNull();
    });

    it("links the built-in Edit to its page by path, in the panel's words", async () => {
        renderActions([{ group: [edit, destroy] }], {
            edit: { url: 'https://app.test/admin/posts/1/edit' },
            delete: {},
        });
        await openMenu(screen.getByRole('button', { name: 'Open actions' }));
        const items = await screen.findAllByRole('menuitem');
        expect(items.map((item) => item.textContent)).toEqual(['Edit', 'Delete']);
        expect(items[0].getAttribute('href')).toBe('/admin/posts/1/edit');
    });

    it('shows a disabled page action as a disabled button, in a row or a menu', async () => {
        const disabled = { disabled: true, tooltip: 'Locked.', url: '/admin/posts/1/edit' };
        renderActions([edit, { group: [{ ...edit, name: 'view', label: 'View' }] }], {
            edit: disabled,
            view: disabled,
        });
        const button = screen.getByRole('button', { name: 'Edit' });
        expect(button.getAttribute('href')).toBeNull();
        expect(button.getAttribute('aria-disabled')).toBe('true');
        await openMenu(screen.getByRole('button', { name: 'Open actions' }));
        const [item] = await screen.findAllByRole('menuitem');
        expect(item.getAttribute('href')).toBeNull();
        expect(item.getAttribute('aria-disabled')).toBe('true');
    });

    it('shows a bulk group as a "Bulk actions" button, with the labels of actions on the selection', async () => {
        const onRun = vi.fn();
        render(<ActionGroupMenu group={{ group: [destroy] }} states={{ delete: {} }} onRun={onRun} bulk />);
        await openMenu(screen.getByRole('button', { name: 'Bulk actions' }));
        const [item] = await screen.findAllByRole('menuitem');
        expect(item.textContent).toBe('Delete');
        fireEvent.click(item);
        expect(onRun).toHaveBeenCalledWith(destroy, expect.anything());
    });

    it('asks to confirm the built-in Delete of the record by its title', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([destroy], { delete: {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Delete' }));
        });
        const dialog = await screen.findByRole('alertdialog', { name: 'Delete “Hello”?' });
        expect(dialog.textContent).toContain('This post will be permanently deleted.');
        // The focus starts on the heading, so that Enter deletes nothing before the user reads what goes.
        await waitFor(() => expect(document.activeElement).toBe(within(dialog).getByRole('heading')));
        const submit = within(dialog).getByRole('button', { name: 'Delete post' });
        expect(submit.className).toContain('bg-(--tone)');
        expect(submit.className).toContain('color-danger');
        fireEvent.click(submit);
        expect(post).toHaveBeenCalledWith('/admin/posts/1/actions/delete', {}, expect.anything());
    });

    it('asks in the words of a built-in that the resource words itself', async () => {
        const discard: Action = { ...destroy, label: 'Discard', icon: 'archive' };
        renderActions([discard], { delete: {} });
        const trigger = screen.getByRole('button', { name: 'Discard' });
        await act(async () => {
            fireEvent.click(trigger);
        });
        const dialog = await screen.findByRole('alertdialog', { name: 'Discard “Hello”' });
        expect(within(dialog).getByRole('button', { name: 'Discard' })).not.toBeNull();
        cleanup();

        renderActions([{ ...discard, modalHeading: 'Discard this post?', modalDescription: 'Its comments stay.' }], {
            delete: {},
        });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Discard' }));
        });
        expect((await screen.findByRole('alertdialog', { name: 'Discard this post?' })).textContent).toContain(
            'Its comments stay.',
        );
    });

    it("gives a view in a modal the action's heading and description", async () => {
        const request = vi.fn().mockResolvedValue({
            data: JSON.stringify({
                resource: { ...resource, form: { columns: {}, components: [] } },
                record: { id: 1, title: 'Hello' },
                optionLabels: {},
                entryUrls: {},
            }),
        });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const view: Action = {
            name: 'view',
            label: 'Look inside',
            requiresConfirmation: false,
            inModal: true,
            slideOver: true,
            modalHeading: 'The post',
            modalDescription: 'As readers see it.',
        };
        renderActions([view], { view: { url: 'https://app.test/admin/posts/1' } });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Look inside' }));
        });
        const dialog = await screen.findByRole('dialog', { name: 'The post' });
        expect(dialog.textContent).toContain('As readers see it.');
        expect(dialog.getAttribute('data-side')).toBe('right');
    });

    it("shows the built-in View in a modal from the resource's record view", async () => {
        const request = vi.fn().mockResolvedValue({
            data: JSON.stringify({
                resource: { ...resource, form: { columns: {}, components: [] } },
                record: { id: 1, title: 'Hello' },
                optionLabels: {},
                entryUrls: {},
            }),
        });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const view: Action = { name: 'view', label: 'View', requiresConfirmation: false, inModal: true };
        renderActions([view], { view: { url: 'https://app.test/admin/posts/1' } });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'View' }));
        });
        expect(await screen.findByText('View Hello')).not.toBeNull();
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({ method: 'get', url: '/admin/posts/1/record-view' }),
        );
    });

    it("shows the View modal's fields as the modal's own, with no page card, in a bottom sheet on a phone (U7, U16)", async () => {
        windowWidth(390);
        const request = vi.fn().mockResolvedValue({
            data: JSON.stringify({
                resource: {
                    ...resource,
                    form: {
                        columns: {},
                        components: [{ component: 'TextInput', name: 'title', label: 'Title', required: false }],
                    },
                },
                record: { id: 1, title: 'Hello' },
                optionLabels: {},
                entryUrls: {},
            }),
        });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const view: Action = { name: 'view', label: 'View', requiresConfirmation: false, inModal: true };
        renderActions([view], { view: { url: 'https://app.test/admin/posts/1' } });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'View' }));
        });
        await screen.findByText('View Hello');
        const dialog = screen.getByRole('dialog');
        expect(dialog.getAttribute('data-presentation')).toBe('sheet');
        expect(within(dialog).getByText('Title')).not.toBeNull();
        expect(dialog.querySelector('.section-card')).toBeNull();
    });

    it("warns with an icon in a danger action's confirmation alone, drawn in its colour beside the heading (U16)", async () => {
        vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([publish], { publish: {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Publish' }));
        });
        const confirmation = await screen.findByRole('alertdialog');
        expect(confirmation.querySelector('[data-slot="alert-dialog-media"], svg[aria-hidden]')).toBeNull();
        // The registry's filled band under the buttons gives way to the dialog's own surface.
        expect(confirmation.classList).toContain('modal');
        cleanup();

        renderActions([destroy], { delete: {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Delete' }));
        });
        const warning = await screen.findByRole('alertdialog');
        expect(warning.querySelector('[data-slot="alert-dialog-media"], .rounded-full')).toBeNull();
        const heading = within(warning).getByRole('heading');
        const icon = heading.querySelector('svg');
        expect(icon?.getAttribute('aria-hidden')).toBe('true');
        expect(icon?.getAttribute('class')).toContain('color-danger');
        // Inline in the heading's first line, which a phone's centred header centres with its text (rather than a flex
        // row whose icon stays at the start).
        expect(icon?.getAttribute('class')?.split(' ')).toEqual(
            expect.arrayContaining(['inline', 'align-text-bottom']),
        );
        expect(heading.className.split(' ')).not.toContain('flex');
        expect(heading.className.split(' ')).toContain('leading-snug');
    });

    it('asks before it drops a change that was made right before the modal closes', async () => {
        renderActions([changeAuthor], { 'change-author': {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Change author' }));
        });
        const dialog = await screen.findByRole('dialog');
        // Both before React runs the change's effects, as two events close together do.
        act(() => {
            fireEvent.change(within(dialog).getByLabelText(/Reason/), { target: { value: 'On leave' } });
            fireEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
        });
        expect(await screen.findByRole('alertdialog', { name: 'Discard your changes?' })).toBeTruthy();
    });

    it("keeps a form modal's buttons outside the body that scrolls", async () => {
        renderActions([{ ...changeAuthor, slideOver: false }], { 'change-author': {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Change author' }));
        });
        const dialog = await screen.findByRole('dialog');
        const body = within(dialog)
            .getByLabelText(/Reason/)
            .closest('.modal-body');
        expect(body).not.toBeNull();
        expect(body?.contains(within(dialog).getByRole('button', { name: 'Cancel' }))).toBe(false);
    });

    it("shows an action's form in a dialog from sm up and in a bottom sheet below it (U16)", async () => {
        const form = { ...changeAuthor, slideOver: false };
        renderActions([form], { 'change-author': {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Change author' }));
        });
        expect((await screen.findByRole('dialog')).getAttribute('data-presentation')).toBe('dialog');
        cleanup();

        windowWidth(390);
        renderActions([form], { 'change-author': {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Change author' }));
        });
        expect((await screen.findByRole('dialog')).getAttribute('data-presentation')).toBe('sheet');
    });

    it("orders a modal's buttons as a dialog's footer does, and moves the footer actions with no room into More (B13)", async () => {
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(160);
        vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (this: HTMLElement) {
            return { width: this.hasAttribute('data-toolbar-more') ? 30 : 60 } as DOMRect;
        });
        const footer: Action = { name: 'preview', label: 'Preview', requiresConfirmation: false };
        renderActions([{ ...changeAuthor, slideOver: false, extraFooterActions: [footer] }], { 'change-author': {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Change author' }));
        });
        const dialog = await screen.findByRole('dialog');
        const row = dialog.querySelector<HTMLElement>('.overflow-toolbar')!;
        const items = [...row.querySelectorAll('[data-toolbar-item]')];
        expect(items.map((item) => item.textContent)).toEqual(['Cancel', 'Preview']);
        expect(items.map((item) => item.hasAttribute('data-overflow'))).toEqual([false, true]);
        expect(row.lastElementChild?.hasAttribute('data-toolbar-primary')).toBe(true);
        expect(within(row.lastElementChild as HTMLElement).getByRole('button', { name: 'Change author' })).toBeTruthy();
        expect(within(row).getByRole('button', { name: 'More' }).closest('[data-overflow]')).toBeNull();
    });

    it("shows the footer actions as the record's modal gives them: hidden without a state, disabled with why, denied with a toast", async () => {
        windowWidth(390);
        const request = vi.fn().mockResolvedValue({
            data: JSON.stringify({
                footerActions: {
                    schedule: { disabled: true, tooltip: 'Only editors schedule posts.' },
                    feature: { authorizationNotification: 'Only editors feature posts.' },
                },
            }),
        });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const schedule: Action = { name: 'schedule', label: 'Schedule instead', requiresConfirmation: false };
        const feature: Action = { name: 'feature', label: 'Feature instead', requiresConfirmation: false };
        const preview: Action = { name: 'preview', label: 'Preview', requiresConfirmation: false };
        renderActions(
            [
                {
                    ...changeAuthor,
                    slideOver: false,
                    recordModal: true,
                    extraFooterActions: [schedule, feature, preview],
                },
            ],
            { 'change-author': {} },
        );
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Change author' }));
        });
        const dialog = await screen.findByRole('dialog');
        await waitFor(() => expect(within(dialog).queryByRole('button', { name: 'Preview' })).toBeNull());
        const disabled = within(dialog).getByRole('button', { name: 'Schedule instead' });
        expect(disabled.getAttribute('aria-disabled')).toBe('true');
        const reason = document.getElementById(disabled.getAttribute('aria-describedby') ?? '');
        expect(reason?.textContent).toBe('Only editors schedule posts.');
        fireEvent.click(disabled);
        expect(request).toHaveBeenCalledTimes(1);
        fireEvent.click(within(dialog).getByRole('button', { name: 'Feature instead' }));
        expect(toast).toHaveBeenCalledWith({ status: 'danger', title: 'Only editors feature posts.' });
        expect(request).toHaveBeenCalledTimes(1);
    });

    it("stacks a bottom sheet's buttons, Cancel first in the footer's reversed column", async () => {
        windowWidth(390);
        const footer: Action = { name: 'preview', label: 'Preview', requiresConfirmation: false };
        renderActions([{ ...changeAuthor, slideOver: false, extraFooterActions: [footer] }], { 'change-author': {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Change author' }));
        });
        const footerBand = (await screen.findByRole('dialog')).querySelector('[data-slot="dialog-footer"]')!;
        expect(footerBand.querySelector('.overflow-toolbar')).toBeNull();
        expect([...footerBand.querySelectorAll('button')].map((button) => button.textContent)).toEqual([
            'Cancel',
            'Preview',
            'Change author',
        ]);
    });
});

function windowWidth(px: number) {
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(px);
}

function triggerClasses(action: Action, view: ActionView) {
    render(<ActionTrigger action={action} state={{}} view={view} running={false} onRun={() => {}} />);
    const trigger = screen.getByRole('button', { name: action.label ?? '' });
    cleanup();
    return trigger.className;
}

const COLORS: Color[] = ['primary', 'gray', 'success', 'warning', 'danger', 'info'];

describe('ActionTrigger', () => {
    it.each(COLORS)('fills a button in %s, or outlines it with `outlined`', (color) => {
        const filled = triggerClasses({ ...archive, color }, 'button').split(' ');
        expect(filled).toEqual(expect.arrayContaining(['bg-(--tone)', 'text-(--tone-foreground)', `color-${color}`]));
        const outlined = triggerClasses({ ...archive, color, outlined: true }, 'button').split(' ');
        expect(outlined).toEqual(expect.arrayContaining(['border-(--tone)', 'text-(--tone-text)', `color-${color}`]));
        expect(outlined).not.toContain('bg-(--tone)');
    });

    // P72 audit: the registry's outline is the page's grey in light mode and a grey slab with a grey border in dark.
    it.each(COLORS)('outlines a button in %s on the card, in its colour in dark mode', (color) => {
        const outlined = triggerClasses({ ...archive, color, outlined: true }, 'button').split(' ');
        expect(outlined).toEqual(expect.arrayContaining(['bg-card', 'dark:bg-transparent', 'dark:border-(--tone)']));
        expect(outlined).not.toContain('dark:border-input');
        expect(outlined).not.toContain('bg-background');
    });

    it('outlines a button without a color on the card, and on the surface under it in dark mode', () => {
        const classes = triggerClasses(archive, 'button').split(' ');
        expect(classes).toEqual(expect.arrayContaining(['border-border', 'bg-card', 'dark:bg-transparent']));
        expect(classes).not.toContain('dark:bg-input/30');
    });

    it.each(COLORS)('colors the text of a link and an icon button in %s', (color) => {
        expect(triggerClasses({ ...archive, color }, 'link')).toContain(`text-(--tone-text) color-${color}`);
        expect(triggerClasses({ ...archive, color, icon: 'pencil' }, 'iconButton')).toContain(
            `text-(--tone-text) color-${color}`,
        );
    });

    // P72 audit 6: a row's action recedes unless its color means something.
    it('draws a link without a color as a neutral ghost button, which names no color', () => {
        render(<ActionTrigger action={archive} state={{}} view="link" running={false} onRun={() => {}} />);
        const trigger = screen.getByRole('button', { name: 'Archive' });
        expect(trigger.className).toContain('hover:bg-accent');
        expect(trigger.className).not.toMatch(/(^|\s)color-|underline-offset|(^|\s)px-0(\s|$)/);
        expect(trigger.getAttribute('data-halogen-button')).toBe('link');
        expect(trigger.hasAttribute('data-halogen-color')).toBe(false);
    });

    // P72 audit 14: a built-in's icon stands for its label or marks a menu's item; beside a label it says nothing more.
    it("draws a built-in's icon on an icon button and in a menu, never beside its label, and a host's everywhere", async () => {
        const icon = (view: ActionView, action: Action = edit) => {
            render(<ActionTrigger action={action} state={{}} view={view} running={false} onRun={() => {}} />);
            const svg = screen.getByRole('button', { name: action.label }).querySelector('svg');
            cleanup();
            return svg !== null;
        };
        expect(icon('button')).toBe(false);
        expect(icon('link')).toBe(false);
        expect(icon('iconButton')).toBe(true);
        expect(icon('button', { ...edit, labeledFrom: 'md' })).toBe(true);
        expect(icon('button', { ...archive, icon: 'pencil' })).toBe(true);
        renderActions([{ group: [edit] }], { edit: { url: 'https://app.test/admin/posts/1/edit' } });
        await openMenu(screen.getByRole('button', { name: 'Open actions' }));
        expect((await screen.findByRole('menuitem', { name: 'Edit' })).querySelector('svg')).not.toBeNull();
    });

    // A field's hint is a line of text: its action keeps that height, and its hit area takes a coarse pointer's target.
    // P72: a neutral ghost button there read as a second label, so the link is a link, in the primary without a color.
    it("draws a hint's link as a line-high link, with its target in its hit area", () => {
        render(<ActionTrigger action={archive} state={{}} view="link" hint running={false} onRun={() => {}} />);
        const trigger = screen.getByRole('button', { name: 'Archive' });
        const classes = trigger.className.split(' ');
        expect(classes).toEqual(
            expect.arrayContaining([
                'h-auto',
                'p-0',
                'color-primary',
                'underline underline-offset-4',
                'relative',
                'hit-area',
            ]),
        );
        expect(classes).not.toContain('h-7');
        expect(classes).not.toContain('hover:bg-accent');
        expect(trigger.hasAttribute('data-halogen-color')).toBe(false);
        cleanup();
        render(
            <ActionTrigger
                action={{ ...archive, color: 'danger' }}
                state={{}}
                view="link"
                hint
                running={false}
                onRun={() => {}}
            />,
        );
        expect(screen.getByRole('button', { name: 'Archive' }).className).toContain('color-danger');
    });

    // P72 T72.3: a card's first line is a line of text too, but its link is a record's action, a neutral ghost button
    // as in the table's row, and only an action's own colour colours it.
    it("keeps a card's link a neutral ghost button a line high, coloured only by the action", () => {
        function Card({ action }: { action: Action }) {
            const runner = useActionRunner({ slug: 'posts', resourceUrl: '/admin/posts' });
            return (
                <RowActions
                    items={[action]}
                    states={{ [action.name]: {} }}
                    resource={resource}
                    record={{ id: 1, title: 'Hello' }}
                    recordUrl="/admin/posts/1"
                    runner={runner}
                    view="link"
                    slots={rowSlots([action], true)}
                    reserved={{ primary: true, menu: false }}
                    inline
                />
            );
        }
        const { rerender } = render(<Card action={archive} />);
        const classes = screen.getByRole('button', { name: 'Archive' }).className.split(' ');
        expect(classes).toEqual(expect.arrayContaining(['hover:bg-accent', 'h-6', 'relative', 'hit-area']));
        expect(classes.filter((name) => /^color-|underline/.test(name))).toEqual([]);
        rerender(<Card action={{ ...archive, color: 'success' }} />);
        const coloured = screen.getByRole('button', { name: 'Archive' }).className.split(' ');
        expect(coloured).toEqual(expect.arrayContaining(['hover:bg-accent', 'color-success']));
        expect(coloured.filter((name) => /underline/.test(name))).toEqual([]);
    });

    it('keeps an inline button a line high, with its target in its hit area', () => {
        render(<ActionTrigger action={archive} state={{}} view="button" inline running={false} onRun={() => {}} />);
        const classes = screen.getByRole('button', { name: 'Archive' }).className.split(' ');
        expect(classes).toEqual(expect.arrayContaining(['h-6', 'relative', 'hit-area']));
        expect(classes).not.toContain('h-7');
    });

    // An entry's suffix follows a line of text, as a field's hint does.
    it("keeps a record's inline action a line high, with its target in its hit area", () => {
        function Suffix() {
            const runner = useActionRunner({ slug: 'posts', resourceUrl: '/admin/posts' });
            return (
                <RecordActions
                    items={[{ ...changeAuthor, icon: 'user-pen' }]}
                    states={{ 'change-author': {} }}
                    resource={resource}
                    record={{ id: 1, title: 'Hello' }}
                    recordUrl="/admin/posts/1"
                    runner={runner}
                    view="iconButton"
                    inline
                />
            );
        }
        render(<Suffix />);
        const classes = screen.getByRole('button', { name: 'Change author' }).className.split(' ');
        expect(classes).toEqual(expect.arrayContaining(['size-6', 'relative', 'hit-area']));
        expect(classes).not.toContain('size-7');
    });

    // P72 audit 3: the density's token sets the height, in place of the registry's size.
    it.each([
        ['sm', 'button', 'h-7', 'h-7'],
        ['md', 'button', 'h-8', 'h-8'],
        ['lg', 'button', 'h-9', 'h-9'],
        ['sm', 'link', 'h-7', 'h-7'],
        ['sm', 'iconButton', 'size-7', 'size-7'],
        ['md', 'iconButton', 'size-8', 'size-8'],
    ] as const)("sizes a %s %s by the density's token, not its registry size", (size, view, registry, token) => {
        const classes = triggerClasses({ ...archive, icon: 'pencil', size }, view).split(' ');
        expect(classes).toContain(token);
        expect(classes).not.toContain(registry);
    });

    it("sizes a trigger without a size as a row's, which its place may raise", () => {
        expect(triggerClasses(archive, 'button').split(' ')).toContain('h-7');
        expect(triggerClasses({ ...archive, size: 'xs' }, 'button')).not.toContain('control');
    });

    it.each(COLORS)('tints a badge in %s, and in gray without a color', (color) => {
        expect(triggerClasses({ ...archive, color }, 'badge')).toContain(`text-(--tone-text) color-${color}`);
        expect(triggerClasses(archive, 'badge')).toContain('text-(--tone-text) color-gray');
    });

    it('sizes a trigger, puts its icon after its label, and shows a count after them', () => {
        render(
            <ActionTrigger
                action={{
                    ...archive,
                    icon: 'pencil',
                    size: 'lg',
                    iconPosition: 'after',
                    badge: { label: '3', color: 'warning', tooltip: 'Three waiting' },
                }}
                state={{}}
                view="button"
                running={false}
                onRun={() => {}}
            />,
        );
        const trigger = screen.getByRole('button', { name: /Archive/ });
        expect(trigger.className).toContain('h-9');
        expect(trigger.firstElementChild?.textContent).toBe('Archive');
        expect(trigger.children[1].tagName.toLowerCase()).toBe('svg');
        const badge = trigger.lastElementChild as HTMLElement;
        expect(badge.textContent).toBe('3 Three waiting');
        expect(badge.className).toContain('color-warning');
        expect(badge.className).not.toContain('absolute');
        expect(badge.className).toContain('text-xs font-medium');
    });

    // P72: on a labelled button the corner's ring met the next button and covered the label's descender.
    it("shows an icon button's count on its corner, where it has no room after a label", () => {
        render(
            <ActionTrigger
                action={{ ...archive, icon: 'pencil', badge: { label: '3', color: 'warning' } }}
                state={{}}
                view="iconButton"
                running={false}
                onRun={() => {}}
            />,
        );
        const badge = screen.getByRole('button', { name: 'Archive' }).lastElementChild as HTMLElement;
        expect(badge.textContent).toBe('3');
        expect(badge.className.split(' ')).toEqual(expect.arrayContaining(['absolute', 'ring-card']));
    });

    it('shows the count of a badge after its label, where it covers none of it', () => {
        render(
            <ActionTrigger
                action={{ ...archive, label: 'Pending', icon: 'clock', badge: { label: '40', color: 'warning' } }}
                state={{}}
                view="badge"
                running={false}
                onRun={() => {}}
            />,
        );
        const trigger = screen.getByRole('button', { name: /Pending/ });
        const [, label, count] = trigger.children;
        expect(label.textContent).toBe('Pending');
        expect(count.textContent).toBe('40');
        expect(count.className).not.toContain('absolute');
        expect(count.className).toContain('text-xs font-medium');
        expect(count.className).toContain('color-warning');
    });

    it('shows the label once its container is as wide as `labeledFrom`, and names the trigger by it below', () => {
        render(
            <ActionTrigger
                action={{ ...archive, icon: 'pencil', labeledFrom: 'md' }}
                state={{}}
                view="button"
                running={false}
                onRun={() => {}}
            />,
        );
        const trigger = screen.getByRole('button', { name: 'Archive' });
        expect(trigger.querySelector('span')?.className).toBe('hidden @md:inline');
    });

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
        expect(trigger.querySelector('span')?.className).toBe('');
        expect(trigger.hasAttribute('aria-label')).toBe(false);
        expect(trigger.querySelector('svg')).toBeNull();
    });

    it("swaps a built-in's icon for its label from `labeledFrom`, never drawing both", () => {
        render(
            <ActionTrigger
                action={{ ...edit, labeledFrom: '4xl' }}
                state={{}}
                view="link"
                running={false}
                onRun={() => {}}
            />,
        );
        const trigger = screen.getByRole('button', { name: 'Edit' });
        expect(trigger.querySelector('svg')?.getAttribute('class')).toContain('@4xl:hidden');
        expect(trigger.querySelector('span')?.className).toBe('hidden @4xl:inline');
    });

    it("words, draws and colors the trigger as the record's state says", () => {
        const feature: Action = { name: 'feature', label: 'Feature', requiresConfirmation: false, icon: 'pin' };
        render(
            <ActionTrigger
                action={feature}
                state={{ label: 'Unfeature', icon: 'pin-off', color: 'gray', badge: { label: '1' } }}
                view="button"
                running={false}
                onRun={() => {}}
            />,
        );
        const trigger = screen.getByRole('button', { name: /Unfeature/ });
        expect(trigger.className).toContain('color-gray');
        expect(trigger.textContent).toBe('Unfeature1');
    });

    it("names a relation manager's create by the model it makes", () => {
        const create: Action = { name: 'create', label: 'New review', requiresConfirmation: false, icon: 'plus' };
        const trigger = (action: Action) => (
            <ActionTrigger
                action={action}
                state={{}}
                view="button"
                running={false}
                modelLabel="review"
                onRun={() => {}}
            />
        );
        const { rerender } = render(trigger(create));
        expect(screen.getByRole('button', { name: 'New review' })).toBeDefined();
        rerender(trigger({ ...create, label: 'Write a review' }));
        expect(screen.getByRole('button', { name: 'Write a review' })).toBeDefined();
    });
});

describe('ActionGroupMenu', () => {
    it('sets its sections apart, headed by their labels, and opens where the group places it', async () => {
        render(
            <ActionGroupMenu
                group={{
                    group: [archive, { group: [publish], label: 'Review' }, destroy],
                    dropdownPlacement: 'top-start',
                    maxHeight: 200,
                }}
                states={{ archive: {}, publish: {}, delete: {} }}
                onRun={() => {}}
            />,
        );
        await openMenu(screen.getByRole('button', { name: 'Open actions' }));
        const menu = await screen.findByRole('menu');
        expect(menu.style.maxHeight).toBe('min(200px, var(--available-height))');
        expect(menu.getAttribute('data-side')).toBe('top');
        expect(menu.getAttribute('data-align')).toBe('start');
        expect(screen.getAllByRole('separator')).toHaveLength(2);
        expect(screen.getByText('Review')).not.toBeNull();
        expect(screen.getAllByRole('menuitem').map((item) => item.textContent)).toEqual([
            'Archive',
            'Publish',
            'Delete',
        ]);
    });

    it("aligns a section's label with its items at the start, in a cell that aligns at the end (B11)", async () => {
        render(
            <div className="text-end">
                <ActionGroupMenu
                    group={{ group: [archive, { group: [publish], label: 'Review' }] }}
                    states={{ archive: {}, publish: {} }}
                    onRun={() => {}}
                />
            </div>,
        );
        await openMenu(screen.getByRole('button', { name: 'Open actions' }));
        const menu = await screen.findByRole('menu');
        expect(menu.className).toContain('text-start');
        expect(menu.className).toContain('w-max!');
        expect(menu.contains(screen.getByText('Review'))).toBe(true);
    });

    it('leaves out a section whose actions the record shows none of', async () => {
        render(
            <ActionGroupMenu
                group={{ group: [archive, { group: [publish], label: 'Review' }] }}
                states={{ archive: {} }}
                onRun={() => {}}
            />,
        );
        await openMenu(screen.getByRole('button', { name: 'Open actions' }));
        await screen.findByRole('menu');
        expect(screen.queryByRole('separator')).toBeNull();
        expect(screen.queryByText('Review')).toBeNull();
    });

    it('shows a button group as joined buttons that run their actions, its icon buttons in a neutral outline', () => {
        const onRun = vi.fn();
        const approve: Action = { ...archive, icon: 'check', view: 'iconButton', color: 'success' };
        render(
            <ActionGroupMenu
                group={{ group: [approve, publish], buttonGroup: true }}
                states={{ archive: {}, publish: {} }}
                onRun={onRun}
            />,
        );
        expect(screen.getByRole('group').getAttribute('data-slot')).toBe('button-group');
        // P72: outlines in two colours met at the seam; the group's outline is neutral and its icons keep their colour.
        const joined = screen.getByRole('button', { name: 'Archive' }).className.split(' ');
        expect(joined).toEqual(expect.arrayContaining(['bg-card', 'text-(--tone-text)', 'color-success']));
        expect(joined).not.toContain('border-(--tone)');
        expect(joined).not.toContain('dark:border-(--tone)');
        fireEvent.click(screen.getByRole('button', { name: 'Publish' }));
        expect(onRun).toHaveBeenCalledWith(publish, expect.anything());
    });

    it("renders a button group's tooltips and menus beside it, so its last button keeps its corner (UX-036, U9)", async () => {
        const approve: Action = { ...archive, icon: 'check', view: 'iconButton' };
        render(
            <ActionGroupMenu
                group={{ group: [approve, publish, { group: [edit], label: 'More' }], buttonGroup: true }}
                states={{ archive: {}, publish: {}, edit: {} }}
                onRun={() => {}}
            />,
        );
        const group = screen.getByRole('group');
        expect([...group.children].map((child) => child.getAttribute('data-slot'))).toEqual([
            'button',
            'button',
            'button',
        ]);
        const beside = group.nextElementSibling!;
        expect(beside.querySelectorAll('[data-slot="tooltip-content"]')).toHaveLength(2);
        await openMenu(screen.getByRole('button', { name: 'More' }));
        expect(beside.contains(await screen.findByRole('menu'))).toBe(true);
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

describe('Authorization notification', () => {
    it("shows the policy's denial as a toast rather than running the action", () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([archive], { archive: { authorizationNotification: 'Only editors archive posts.' } });
        fireEvent.click(screen.getByRole('button', { name: 'Archive' }));
        expect(post).not.toHaveBeenCalled();
        expect(toast).toHaveBeenCalledWith({ status: 'danger', title: 'Only editors archive posts.' });
    });
});

describe('Deep links', () => {
    function renderAt(address: string, actions: ActionItem[]) {
        window.history.replaceState({}, '', address);
        function List() {
            const runner = useActionRunner({ slug: 'posts', resourceUrl: '/admin/posts', deepLinks: actions });
            return <>{runner.modal}</>;
        }
        render(<List />);
    }

    it("opens the action's modal on the record once the server authorizes it, and drops the link", async () => {
        const replace = vi.spyOn(router, 'replace').mockImplementation(() => {});
        const request = vi.fn().mockResolvedValue({ data: '{}' });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        renderAt('/admin/posts?page=2&action=publish&record=12', [archive, { group: [publish] }]);
        expect(replace).toHaveBeenCalledWith(expect.objectContaining({ url: '/admin/posts?page=2' }));
        expect(await screen.findByRole('alertdialog')).not.toBeNull();
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({
                url: '/admin/posts/12/action-modal',
                params: { action: 'publish' },
            }),
        );
    });

    it('shows a refusal, and no modal, when the server denies the action', async () => {
        vi.spyOn(router, 'replace').mockImplementation(() => {});
        const request = vi.fn().mockRejectedValue(new Error('403'));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        renderAt('/admin/posts?action=publish&record=12', [publish]);
        await waitFor(() => expect(toast).toHaveBeenCalledWith(expect.objectContaining({ status: 'danger' })));
        expect(screen.queryByRole('alertdialog')).toBeNull();
    });

    it('asks before it runs an action without a modal, with the version that the link carries', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        vi.spyOn(router, 'replace').mockImplementation(() => {});
        const request = vi.fn().mockResolvedValue({ data: '{}' });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        renderAt('/admin/posts?action=archive&record=12&version=3', [archive]);
        const dialog = await screen.findByRole('alertdialog');
        expect(post).not.toHaveBeenCalled();
        fireEvent.click(within(dialog).getByRole('button', { name: 'Archive' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/12/actions/archive?version=3', {}, expect.anything());
    });

    it('leaves alone a link to an action of another part of the page', async () => {
        const replace = vi.spyOn(router, 'replace').mockImplementation(() => {});
        const getClient = vi.spyOn(http, 'getClient');
        for (const address of ['?action=publish', '?action=publish&records[]=12', '?action=feature&record=12'])
            renderAt(`/admin/posts${address}`, [publish]);
        await act(async () => {});
        expect(replace).not.toHaveBeenCalled();
        expect(getClient).not.toHaveBeenCalled();
        expect(screen.queryByRole('alertdialog')).toBeNull();
    });
});

describe("A table widget's runs", () => {
    const widget = 'widget:latest-posts';
    const defaults = { only: [widget, 'navigationBadges'] };

    it("reload the widget and the navigation's badges alone, rather than every widget of the dashboard", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const approve: Action = { name: 'approve', label: 'Approve', requiresConfirmation: false };
        renderActions(
            [archive, approve],
            { archive: {}, approve: { optimistic: { status: 'approved' } } },
            widget,
            defaults,
        );
        fireEvent.click(screen.getByRole('button', { name: 'Archive' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/1/actions/archive',
            {},
            expect.objectContaining({ only: [widget, 'navigationBadges'] }),
        );
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Approve' }));
        });
        expect(post).toHaveBeenLastCalledWith(
            '/admin/posts/1/actions/approve',
            {},
            expect.objectContaining({ only: [widget, 'navigationBadges'], optimistic: expect.any(Function) }),
        );
    });

    it("read their modal's record from the resource, which the dashboard serves none of", async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const request = vi.fn().mockResolvedValue({ data: '{}' });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        renderActions([{ ...publish, recordModal: true }], { publish: {} }, widget, defaults);
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Publish' }));
        });
        const dialog = await screen.findByRole('alertdialog', { name: 'Publish “Hello”' });
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({ url: '/admin/posts/1/action-modal', params: { action: 'publish' } }),
        );
        fireEvent.click(within(dialog).getByRole('button', { name: 'Publish' }));
        expect(post).toHaveBeenCalledWith(
            '/admin/posts/1/actions/publish',
            {},
            expect.objectContaining({ only: [widget, 'navigationBadges'] }),
        );
    });
});
