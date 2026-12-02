// @vitest-environment jsdom
import { router } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { useActionRunner } from '@/components/actions/action-runner';
import { RecordActions } from '@/components/actions/record-actions';
import type { Action, ActionItem, RecordActionState } from '@/types';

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
const openOriginal: Action = {
    name: 'open-original',
    label: 'Open original',
    requiresConfirmation: false,
    shouldOpenUrlInNewTab: true,
};

function renderActions(items: ActionItem[], states: Record<string, RecordActionState>, menuItems?: () => string) {
    function Row() {
        const runner = useActionRunner('posts', '/admin/posts');
        return (
            <>
                <RecordActions
                    items={items}
                    states={states}
                    recordUrl="/admin/posts/1"
                    runner={runner}
                    view="link"
                    menuItems={menuItems}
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

    it('groups actions in a menu that the built-in items join, and links a URL action', async () => {
        renderActions(
            [archive, { group: [changeAuthor, openOriginal] }],
            { archive: {}, 'open-original': { url: 'https://example.com/hello' } },
            () => 'Built-in',
        );
        expect(screen.getAllByRole('button', { name: 'Open actions' })).toHaveLength(1);
        await openMenu(screen.getByRole('button', { name: 'Open actions' }));
        const items = await screen.findAllByRole('menuitem');
        expect(items.map((item) => item.textContent)).toEqual(['Open original']);
        expect(items[0].getAttribute('href')).toBe('https://example.com/hello');
        expect(items[0].getAttribute('target')).toBe('_blank');
        expect(items[0].getAttribute('rel')).toBe('noopener noreferrer');
        expect(screen.getByText('Built-in')).not.toBeNull();
    });

    it('shows the built-in items in a menu of their own without a default group', () => {
        renderActions([archive, { group: [openOriginal], label: 'More' }], { archive: {} }, () => 'Built-in');
        expect(screen.queryByRole('button', { name: 'More' })).toBeNull();
        expect(screen.getByRole('button', { name: 'Open actions' })).not.toBeNull();
    });
});
