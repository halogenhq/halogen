// @vitest-environment jsdom
import { isWindowBottomCovered } from '@halogenhq/core';
import translations from '@halogenhq/core/lang/en.json';
import { cleanup, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { tick } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { fittingCount, takenWidth } from '@/components/patterns/toolbar';
import * as scenes from '@/test/patterns.svelte';
import { draw } from '@/test/render';

afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

function windowWidth(px: number) {
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(px);
}

// What a page keeps of a dialog that it opens.
const heldOpen = () => ({ open: true });

const button = (name: string) => screen.getByRole('button', { name });
const items = ['Publish', 'Schedule', 'Archive'].map((key) => ({ key }));

// Whether each of the toolbar's controls is out of its row, in its "More" menu.
function outOfRow() {
    const row = screen.getByRole('group', { name: 'Post actions' });
    return [...row.querySelectorAll('[data-toolbar-item]')].map((item) => item.hasAttribute('data-overflow'));
}

function layout(row: number, width: (element: HTMLElement) => number) {
    vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(row);
    return vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (this: HTMLElement) {
        return { width: width(this) } as DOMRect;
    });
}
const isMore = (element: HTMLElement) => element.hasAttribute('data-toolbar-more');

describe('Toolbar', () => {
    it('keeps every control that fits, and reserves the "More" button only when some do not', () => {
        expect(fittingCount([40, 40, 40], 140, 8, 32)).toBe(3);
        expect(fittingCount([40, 40, 40], 120, 8, 32)).toBe(1);
        expect(fittingCount([40, 40, 40], 30, 8, 32)).toBe(0);
        expect(fittingCount([], 0, 8, 32)).toBe(0);
        expect(fittingCount([40, 40, 40], 88, 8, 0)).toBe(2);
        expect(fittingCount([40, 40, 40], 87, 8, 0)).toBe(1);
        expect(fittingCount([72.4], 72, 8, 32)).toBe(1);
        expect(takenWidth([80, 90], 300, 8, 36, false), 'all of them, without a menu').toBe(178);
        expect(takenWidth([80, 90, 100], 220, 8, 36, false), 'one and the menu').toBe(124);
        expect(takenWidth([80, 90], 60, 8, 36, true), 'the menu alone').toBe(36);
        expect(takenWidth([], 300, 8, 36, false)).toBe(0);
    });

    it('moves the controls that do not fit into its "More" menu, by their measured widths', async () => {
        layout(100, (element) => (isMore(element) ? 30 : 40));
        draw(scenes.toolbar, items);
        await tick();
        expect(outOfRow()).toEqual([false, true, true]);
        expect(button('Archive').closest<HTMLElement>('[data-toolbar-item]')!.inert).toBe(true);
        expect(button('More').closest('[data-overflow]')).toBeNull();
    });

    // Each measure lays the page out, and a toolbar renders with every answer that its page shows.
    it('measures its row as a control changes its width or leaves, and not as it renders', async () => {
        let resized = () => {};
        vi.stubGlobal(
            'ResizeObserver',
            class {
                constructor(callback: () => void) {
                    resized = callback;
                }
                observe() {}
                unobserve() {}
                disconnect() {}
            },
        );
        let width = 40;
        const measure = layout(140, (element) => (isMore(element) ? 30 : width));
        const { redraw } = draw(scenes.toolbar, items);
        await tick();
        expect(outOfRow()).toEqual([false, false, false]);
        expect(button('More').closest('[data-overflow]')).toBeTruthy();
        measure.mockClear();
        await redraw(items.map((item) => ({ ...item })));
        expect(measure).not.toHaveBeenCalled();

        width = 60;
        resized();
        await tick();
        expect(outOfRow()).toEqual([false, true, true]);
        await redraw(items.slice(1));
        await tick();
        expect(outOfRow()).toEqual([false, false]);
    });

    it('keeps the room of its primary control and of a menu that has entries of its own first', async () => {
        layout(200, (element) => (isMore(element) ? 30 : element.hasAttribute('data-toolbar-primary') ? 60 : 40));
        draw(scenes.actionToolbar, { items, hasPrimary: true });
        await tick();
        // 200 less the primary (60) and the "More" button (30) with their gaps leaves room for two of the three.
        expect(outOfRow()).toEqual([false, false, true]);
        expect(screen.getByRole('group', { name: 'Post actions' }).lastElementChild?.textContent).toBe('Edit');
        expect(button('More').closest('[data-overflow]')).toBeNull();
    });

    it('ends its "More" menu with its own entries, apart from the controls out of the row', async () => {
        layout(100, (element) => (isMore(element) ? 30 : 40));
        draw(scenes.actionToolbar, { items, hasPrimary: false });
        await userEvent.click(button('More'));
        const menu = await screen.findByRole('menu');
        expect(
            [...menu.querySelectorAll('[role="menuitem"], [role="separator"]')].map(
                (item) => item.textContent?.trim() || '—',
            ),
        ).toEqual(['Schedule', 'Archive', '—', 'Delete']);
    });
});

describe('PageHeader', () => {
    it('heads the page, and leaves the title what a toolbar takes less than its share of the row', async () => {
        // An open dialog of an action, in the top layer, is out of the room that the actions take.
        layout(500, (element) => (element.hasAttribute('popover') ? 1280 : isMore(element) ? 36 : 90));
        draw(scenes.headings, items);
        await tick();
        const heading = screen.getByRole('heading', { level: 1, name: 'Posts' });
        expect(screen.getByText('Every story of the magazine.')).toBeTruthy();
        expect(heading.parentElement!.style.getPropertyValue('--actions-width')).toBe('127px');
    });

    it("puts the page's filters under the title's row, and on the title's line without actions", async () => {
        const { redraw } = draw(scenes.headerWith, true);
        const row = screen.getByRole('heading', { level: 1 }).parentElement!;
        const filters = () => screen.getByRole('form', { name: 'Filters' });
        expect(row.contains(button('New post'))).toBe(true);
        expect(row.parentElement!.contains(filters())).toBe(false);
        expect(row.compareDocumentPosition(filters())).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
        await redraw(false);
        expect(row.parentElement!.contains(filters())).toBe(true);
    });
});

describe('Button', () => {
    it('keeps its name and its focus while what it started runs, and runs nothing twice', async () => {
        const onclick = vi.fn();
        const { redraw } = draw(scenes.pendingButton, { pending: false, onclick });
        const exports = button('Export');
        exports.focus();
        await redraw({ pending: true, onclick });
        exports.click();
        expect(onclick).not.toHaveBeenCalled();
        expect(document.activeElement).toBe(exports);
        expect(exports.getAttribute('aria-busy')).toBe('true');
        expect(button('Export')).toBe(exports);
    });

    it("draws an alert dialog's two answers", async () => {
        const onOpenChange = vi.fn();
        draw(scenes.alertDialog, onOpenChange);
        await tick();
        expect(button('Delete').className, 'the one that destroys is filled').toContain('bg-(--tone)');
        await userEvent.click(button('Cancel'));
        expect(onOpenChange).toHaveBeenCalledWith(false, expect.anything());
    });
});

describe('ActionButton', () => {
    const classes = (name: string) => button(name).className.split(' ');

    it("fills or outlines a coloured button, and colours a link's and an icon's text and a badge's tint", () => {
        draw(scenes.actionButtons, {
            Publish: { color: 'success' },
            Delete: { color: 'danger', outlined: true },
            Export: {},
            Reject: { view: 'link', color: 'danger' },
            Approve: { view: 'iconButton', color: 'success' },
            Pending: { view: 'badge', color: 'warning' },
        });
        expect(classes('Publish')).toEqual(expect.arrayContaining(['bg-(--tone)', 'color-success']));
        expect(classes('Delete')).toEqual(expect.arrayContaining(['border-(--tone)/50', 'color-danger']));
        expect(classes('Export').some((name) => name.startsWith('color-'))).toBe(false);
        for (const [name, color] of [
            ['Reject', 'color-danger'],
            ['Approve', 'color-success'],
        ]) {
            expect(classes(name)).toEqual(expect.arrayContaining(['text-(--tone-text)', color]));
            expect(classes(name)).not.toContain('bg-(--tone)');
        }
        expect(classes('Pending')).toEqual(expect.arrayContaining(['bg-(--tone)/10', 'color-warning']));
    });

    it("takes a row's height until it names a size, and a line of text's inside one", () => {
        draw(scenes.actionButtons, {
            Row: {},
            Form: { size: 'md' },
            Page: { view: 'iconButton', size: 'lg' },
            Line: { size: 'md', inline: true },
        });
        expect(['Row', 'Form', 'Page', 'Line'].map((name) => button(name).dataset.size)).toEqual([
            'sm',
            'default',
            'icon-lg',
            'xs',
        ]);
    });

    it('carries the frozen hooks of its look and its colour, and lets the caller add classes', () => {
        draw(scenes.actionButtons, {
            Save: { color: 'primary' },
            Delete: { color: 'danger', outlined: true, class: 'ms-auto' },
            Edit: { view: 'link' },
            Copy: { view: 'iconButton' },
            Draft: { view: 'badge' },
        });
        const hooks = (name: string) => [button(name).dataset.halogenButton, button(name).dataset.halogenColor];
        expect(hooks('Save')).toEqual(['solid', 'primary']);
        expect(hooks('Delete')).toEqual(['outline', 'danger']);
        expect(hooks('Edit')).toEqual(['link', undefined]);
        expect(hooks('Copy')).toEqual(['icon', undefined]);
        expect(hooks('Draft')).toEqual(['badge', 'gray']);
        expect(classes('Delete')).toContain('ms-auto');
    });
});

describe('StatusBadge and Banner', () => {
    it("tint a state and a message in their colour's surfaces", () => {
        draw(scenes.badges, undefined);
        const badge = screen.getByText('In review').parentElement!;
        expect(badge.className).toContain('color-warning');
        expect(badge.tagName).toBe('SPAN');
        expect(badge.hasAttribute('data-halogen-badge')).toBe(true);
        expect(badge.dataset.halogenColor).toBe('warning');
        expect(screen.getByRole('alert').textContent).toContain('Not saved');
        expect(screen.getByRole('status').className).toContain('color-info');
    });
});

describe('ResponsiveDialog', () => {
    it("is a dialog from sm up, and below it a sheet that covers the window's bottom while it is open", async () => {
        draw(scenes.responsive, true);
        expect((await screen.findByRole('dialog')).dataset.presentation).toBe('dialog');
        expect(button('Close')).toBeTruthy();
        expect(isWindowBottomCovered()).toBe(false);
        cleanup();

        windowWidth(390);
        const { redraw } = draw(scenes.responsive, true);
        expect((await screen.findByRole('dialog')).dataset.presentation).toBe('sheet');
        expect(isWindowBottomCovered()).toBe(true);
        await redraw(false);
        expect(isWindowBottomCovered()).toBe(false);
    });

    it('tells the state that its caller holds as Escape and Close dismiss it', async () => {
        for (const dismiss of [
            () => userEvent.keyboard('{Escape}'),
            () => userEvent.click(button(translations['layout.close'])),
        ]) {
            const held = heldOpen();
            draw(scenes.heldResponsive, held);
            await screen.findByRole('dialog');
            await dismiss();
            expect(held.open).toBe(false);
            cleanup();
        }
    });
});

describe('DialogContent and SheetContent', () => {
    it("close with a button in the panel's language, which a dialog may leave out", async () => {
        const onOpenChange = vi.fn();
        draw(scenes.dialog, { onOpenChange });
        const dialog = await screen.findByRole('dialog', { name: 'Recovery codes' });
        expect(dialog.hasAttribute('data-halogen-modal')).toBe(true);
        await userEvent.click(within(dialog).getByRole('button', { name: translations['layout.close'] }));
        expect(onOpenChange.mock.calls[0][0]).toBe(false);
        cleanup();

        draw(scenes.dialog, { showCloseButton: false });
        expect(within(await screen.findByRole('dialog')).queryByRole('button')).toBeNull();
        cleanup();

        const onSheetChange = vi.fn();
        draw(scenes.sheet, onSheetChange);
        await userEvent.click(await screen.findByRole('button', { name: translations['layout.close'] }));
        expect(onSheetChange.mock.calls[0][0]).toBe(false);
    });
});

describe('FilterButton and FilterChips', () => {
    it('counts the active filters after its label', async () => {
        const { redraw } = draw(scenes.filterButton, 2);
        const filters = button('Filters 2');
        await redraw(0);
        expect(button('Filters')).toBe(filters);
    });

    it('lists each active filter as a chip, whose button removes it unless it stays', async () => {
        const onRemove = vi.fn();
        draw(scenes.filterChips, [
            { key: 'status', label: 'Status: Draft', onRemove },
            { key: 'title', label: 'Title: Go', onRemove },
            { key: 'desk', label: 'Desk: Rust', onRemove: null },
        ]);
        const list = screen.getByRole('list', { name: 'Filters' });
        expect(within(list).getAllByRole('listitem')).toHaveLength(3);
        expect(
            within(list)
                .getAllByRole('button')
                .map((item) => item.getAttribute('aria-label') ?? item.textContent),
        ).toEqual(['Remove Status: Draft', 'Title: Go', 'Remove Title: Go']);
        await userEvent.click(button('Remove Status: Draft'));
        expect(onRemove).toHaveBeenCalledOnce();
        expect(document.activeElement, 'the next chip takes the focus').toBe(button('Remove Title: Go'));
        expect(list.contains(button('Reset'))).toBe(false);
    });
});

describe('SelectionBar', () => {
    it('holds the count as a status, the offer to select every match and the button that clears it', async () => {
        const onClear = vi.fn();
        const onSelectAll = vi.fn();
        draw(scenes.selection, { onSelectAll, onClear });
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        expect(within(bar).getByRole('status').textContent).toBe('3 selected');
        expect(within(bar).getByRole('button', { name: 'Publish' })).toBeTruthy();
        await userEvent.click(button('Select all 40 posts'));
        await userEvent.click(button('Clear selection'));
        expect(onSelectAll).toHaveBeenCalledOnce();
        expect(onClear).toHaveBeenCalledOnce();
    });
});

describe('Section', () => {
    it('groups its content under its title, a level down inside another section', () => {
        draw(scenes.nested, undefined);
        const section = screen.getByRole('group', { name: 'Publishing' });
        expect(section.hasAttribute('data-halogen-section')).toBe(true);
        expect(within(section).getByRole('heading', { level: 2, name: 'Publishing' })).toBeTruthy();
        expect(within(section).getByRole('heading', { level: 3, name: 'Embargo' })).toBeTruthy();
        const header = section.querySelector('[data-slot="card-header"]')!;
        expect(header.textContent).toContain('When the post goes out.');
        expect(header.contains(button('Schedule'))).toBe(true);
        expect(section.querySelector('[data-slot="card-content"]')!.contains(button('Save'))).toBe(false);
    });

    it('hides its content from a toggle named by its title, and keeps the content mounted', async () => {
        const onOpenChange = vi.fn();
        draw(scenes.collapsible, onOpenChange);
        const toggle = button('Publishing');
        const section = screen.getByRole('group', { name: 'Publishing' });
        expect(toggle.getAttribute('aria-expanded')).toBe('true');
        expect(section.dataset.halogenState).toBe('expanded');
        await userEvent.click(toggle);
        expect(onOpenChange).toHaveBeenCalledWith(false);
        expect(toggle.getAttribute('aria-expanded')).toBe('false');
        expect(section.dataset.halogenState).toBe('collapsed');
        expect(screen.getByLabelText('Publish at')).toBeTruthy();
    });

    it("sets an aside's title on the page beside its card, and in a card that holds it already", async () => {
        const cardOf = (element: HTMLElement) => element.closest('[data-halogen-card]');
        const { redraw } = draw(scenes.aside, false);
        expect(cardOf(screen.getByRole('heading', { name: 'Account' }))).toBeNull();
        expect(cardOf(screen.getByLabelText('Name'))).not.toBeNull();
        expect(cardOf(button('Save'))).toBe(cardOf(screen.getByLabelText('Name')));
        await redraw(true);
        expect(cardOf(screen.getByRole('heading', { name: 'Account' }))).not.toBeNull();
        expect(cardOf(screen.getByRole('heading', { name: 'Account' }))).toBe(cardOf(screen.getByLabelText('Name')));
    });

    it('takes another role, such as a landmark, under the same name', () => {
        draw(scenes.region, undefined);
        expect(screen.getByRole('region', { name: 'AI access' }).hasAttribute('data-halogen-section')).toBe(true);
        expect(screen.queryByRole('group', { name: 'AI access' })).toBeNull();
    });
});

it("PopupSearch searches a popup's options from a named field", async () => {
    draw(scenes.popupSearch, undefined);
    const search = await screen.findByRole('combobox', { name: 'Search Category' });
    expect(search.getAttribute('placeholder')).toBe('Search…');
    expect(screen.queryByRole('button', { name: /open/i })).toBeNull();
});

it('DescriptionList, EmptyState and StickyActionBar draw their parts', () => {
    draw(scenes.parts, undefined);
    expect(screen.getAllByRole('term').map((term) => term.textContent)).toEqual(['Author', 'Desk']);
    expect(screen.getAllByRole('definition').map((value) => value.innerHTML.replaceAll(/<!--.*?-->/g, ''))).toEqual([
        'Ada',
        '<b>desk</b>',
    ]);
    const state = screen.getByRole('heading', { name: 'No messages', level: 3 }).closest('[data-halogen-empty-state]')!;
    expect(state.lastElementChild?.textContent).toBe('End');
    expect(button('Save').closest('[data-sticky-action-bar]')!.className.split(' ')).toContain('sticky-action-bar');
});

it('Segmented keeps one of its set, whose press again picks nothing', async () => {
    const onValueChange = vi.fn();
    draw(scenes.segments, { value: 'table', onValueChange });
    await userEvent.click(button('Table'));
    expect(onValueChange).not.toHaveBeenCalled();
    await userEvent.click(button('Grid'));
    expect(onValueChange).toHaveBeenCalledExactlyOnceWith('grid');
});

describe('Tip, NameTip and Reason', () => {
    const describedBy = (element: HTMLElement) =>
        document.getElementById(element.getAttribute('aria-describedby') ?? '')?.textContent.trim();

    it.each([
        ['each its own popup', false],
        ['the one that they share', true],
    ])('describe, name or give the reason of their trigger, in %s', async (_, isShared) => {
        draw(scenes.tips, isShared);
        await tick();
        expect(describedBy(button('Origin'))).toBe('Written by hand');
        expect(button('Copy').getAttribute('aria-describedby')).toBeNull();
        expect(button('Copy').getAttribute('aria-keyshortcuts')).toMatch(/\+C$/i);
        expect(describedBy(button('Publish'))).toBe('The post is locked');

        await userEvent.hover(button('Copy'));
        const tooltip = await screen.findByRole('tooltip');
        expect(tooltip.textContent).toContain('Copy');
        expect(tooltip.querySelector('kbd')).toBeTruthy();
        await userEvent.unhover(button('Copy'));

        await userEvent.click(button('Publish'));
        expect((await screen.findByRole('dialog')).textContent).toBe('The post is locked');
    });
});
