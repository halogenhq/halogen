// @vitest-environment jsdom
import { http, router } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ActionGroupMenu } from '@/components/actions/action-group-menu';
import { useActionRunner } from '@/components/actions/action-runner';
import { RecordActions } from '@/components/actions/record-actions';
import type { Action, ActionItem, RecordActionState, Resource } from '@/types';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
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
    shouldOpenUrlInNewTab: true,
};

function renderActions(items: ActionItem[], states: Record<string, RecordActionState>) {
    function Row() {
        const runner = useActionRunner('posts', '/admin/posts');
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
                />
                {runner.modal}
            </>
        );
    }
    render(<Row />);
}

/** Opens the menu of `trigger`, as a pointer does. */
async function openMenu(trigger: HTMLElement) {
    await act(async () => {
        fireEvent.click(trigger);
    });
}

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

    it('asks to confirm, with the default description and button, before it runs', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([publish], { publish: {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Publish' }));
        });
        const dialog = await screen.findByRole('alertdialog');
        expect(dialog.textContent).toContain('Are you sure you would like to do this?');
        expect(post).not.toHaveBeenCalled();
        fireEvent.click(screen.getByRole('button', { name: 'Confirm' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/1/actions/publish', {}, expect.anything());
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
        render(
            <ActionGroupMenu
                group={{ group: [destroy] }}
                actions={[destroy]}
                states={{ delete: {} }}
                onRun={onRun}
                bulk
            />,
        );
        await openMenu(screen.getByRole('button', { name: 'Bulk actions' }));
        const [item] = await screen.findAllByRole('menuitem');
        expect(item.textContent).toBe('Delete selected');
        fireEvent.click(item);
        expect(onRun).toHaveBeenCalledWith(destroy, expect.anything());
    });

    it('asks to confirm the built-in Delete of the record by its title', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        renderActions([destroy], { delete: {} });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Delete' }));
        });
        const dialog = await screen.findByRole('alertdialog');
        expect(dialog.textContent).toContain('Delete Hello?');
        expect(dialog.textContent).toContain('This post will be permanently deleted.');
        fireEvent.click(screen.getAllByRole('button', { name: 'Delete' }).at(-1)!);
        expect(post).toHaveBeenCalledWith('/admin/posts/1/actions/delete', {}, expect.anything());
    });

    it('shows the built-in View in a modal from a partial reload of the View page', async () => {
        const request = vi.fn().mockResolvedValue({
            data: JSON.stringify({
                component: 'Halogen/Resources/View',
                props: {
                    resource: { ...resource, form: { columns: {}, components: [] } },
                    record: { id: 1, title: 'Hello' },
                    optionLabels: {},
                },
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
            expect.objectContaining({
                url: '/admin/posts/1',
                headers: expect.objectContaining({ 'X-Inertia-Partial-Component': 'Halogen/Resources/View' }),
            }),
        );
    });
});
