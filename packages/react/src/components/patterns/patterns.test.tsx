// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, renderHook, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { isWindowBottomCovered } from '@halogenhq/core';
import translations from '@halogenhq/core/lang/en.json';
import { AlertDialog, AlertDialogContent, AlertDialogTitle } from '@/components/ui/alert-dialog';
import { Combobox, ComboboxContent, ComboboxList, ComboboxTrigger } from '@/components/ui/combobox';
import { Dialog, DialogTitle } from '@/components/ui/dialog';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { ActionButton } from '@/components/patterns/action-button';
import { AlertDialogAction, AlertDialogCancel } from '@/components/patterns/alert-dialog';
import { Button } from '@/components/patterns/button';
import { Banner } from '@/components/patterns/banner';
import { DescriptionList } from '@/components/patterns/description-list';
import { DialogContent } from '@/components/patterns/dialog';
import { EmptyState } from '@/components/patterns/empty-state';
import { FilterButton, FilterChips } from '@/components/patterns/filter-button';
import { PageHeader } from '@/components/patterns/page-header';
import { PopupSearch } from '@/components/patterns/popup-search';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Section } from '@/components/patterns/section';
import { SelectionBar } from '@/components/patterns/selection-bar';
import { StatusBadge } from '@/components/patterns/status-badge';
import { StickyActionBar } from '@/components/patterns/sticky-action-bar';
import { fittingCount, Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
import { useIsBelow } from '@/hooks/use-breakpoint';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

function windowWidth(px: number) {
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(px);
}

const items: ToolbarItem[] = ['Publish', 'Schedule', 'Archive'].map((label) => ({
    key: label,
    control: <button type="button">{label}</button>,
    menuItem: <DropdownMenuItem>{label}</DropdownMenuItem>,
}));

describe('useIsBelow', () => {
    it("matches the window against the theme's breakpoint", () => {
        windowWidth(700);
        expect(renderHook(() => useIsBelow('sm')).result.current).toBe(false);
        expect(renderHook(() => useIsBelow('md')).result.current).toBe(true);
    });
});

// Whether each of the toolbar's controls is out of its row, in its "More" menu.
function outOfRow() {
    const toolbar = screen.getByRole('group', { name: 'Post actions' });
    return [...toolbar.querySelectorAll('[data-toolbar-item]')].map((item) => item.hasAttribute('data-overflow'));
}

describe('Toolbar', () => {
    it('keeps every control that fits, and reserves the "More" button only when some do not', () => {
        expect(fittingCount([40, 40, 40], 140, 8, 32)).toBe(3);
        expect(fittingCount([40, 40, 40], 120, 8, 32)).toBe(1);
        expect(fittingCount([40, 40, 40], 30, 8, 32)).toBe(0);
        expect(fittingCount([], 0, 8, 32)).toBe(0);
        expect(fittingCount([40, 40, 40], 88, 8, 0)).toBe(2);
        expect(fittingCount([40, 40, 40], 87, 8, 0)).toBe(1);
        expect(fittingCount([72.4], 72, 8, 32)).toBe(1);
    });

    it('moves the controls that do not fit into its "More" menu, by their measured widths', () => {
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(100);
        vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (this: HTMLElement) {
            return { width: this.hasAttribute('data-toolbar-more') ? 30 : 40 } as DOMRect;
        });
        render(<Toolbar items={items} label="Post actions" />);
        expect(outOfRow()).toEqual([false, true, true]);
        expect(screen.getByRole('button', { name: 'Archive' }).closest('[inert]')).toBeTruthy();
        expect(screen.getByRole('button', { name: 'More' }).closest('[data-overflow]')).toBeNull();
    });

    // Each measure lays the page out, and a toolbar renders with every answer that its page shows.
    it('measures its row as a control changes its width or leaves, and not as it renders', () => {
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
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(140);
        const measure = vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (
            this: HTMLElement,
        ) {
            return { width: this.hasAttribute('data-toolbar-more') ? 30 : width } as DOMRect;
        });
        try {
            const { rerender } = render(<Toolbar items={items} label="Post actions" />);
            expect(outOfRow()).toEqual([false, false, false]);
            measure.mockClear();
            rerender(<Toolbar items={items.map((item) => ({ ...item }))} label="Post actions" />);
            expect(measure).not.toHaveBeenCalled();

            width = 60;
            act(() => resized());
            expect(outOfRow()).toEqual([false, true, true]);
            rerender(<Toolbar items={items.slice(1)} label="Post actions" />);
            expect(outOfRow()).toEqual([false, false]);
        } finally {
            vi.unstubAllGlobals();
        }
    });

    // P72 audit 3: the "More" button is as high as the band of controls it ends.
    it('sizes its "More" button by the control height', () => {
        render(<Toolbar items={items} label="Post actions" />);
        expect(screen.getByRole('button', { name: 'More' }).className.split(' ')).toContain('size-control');
    });

    it('hides its "More" button while every control fits', () => {
        render(<Toolbar items={items} label="Post actions" />);
        expect(outOfRow()).toEqual([false, false, false]);
        expect(screen.getByRole('button', { name: 'More' }).closest('[data-overflow]')).toBeTruthy();
    });

    it('keeps the room of its primary control and of a menu that has entries of its own first', () => {
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(200);
        vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (this: HTMLElement) {
            if (this.hasAttribute('data-toolbar-more')) return { width: 30 } as DOMRect;
            return { width: this.hasAttribute('data-toolbar-primary') ? 60 : 40 } as DOMRect;
        });
        render(
            <Toolbar
                items={items}
                primary={<button type="button">Edit</button>}
                menuEnd={<DropdownMenuItem>Delete</DropdownMenuItem>}
                label="Post actions"
            />,
        );
        // 200 less the primary (60) and the "More" button (30) with their gaps leaves room for two of the three.
        expect(outOfRow()).toEqual([false, false, true]);
        const toolbar = screen.getByRole('group', { name: 'Post actions' });
        expect([...toolbar.children].at(-1)?.textContent).toBe('Edit');
        expect(screen.getByRole('button', { name: 'More' }).closest('[data-overflow]')).toBeNull();
    });

    it('ends its "More" menu with its own entries, apart from the controls out of the row', async () => {
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(100);
        vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (this: HTMLElement) {
            return { width: this.hasAttribute('data-toolbar-more') ? 30 : 40 } as DOMRect;
        });
        render(<Toolbar items={items} menuEnd={<DropdownMenuItem>Delete</DropdownMenuItem>} label="Post actions" />);
        fireEvent.click(screen.getByRole('button', { name: 'More' }));
        const menu = await screen.findByRole('menu');
        expect(
            [...menu.querySelectorAll('[role="menuitem"], [role="separator"]')].map((item) => item.textContent || '—'),
        ).toEqual(['Schedule', 'Archive', '—', 'Delete']);
    });
});

describe('PageHeader', () => {
    it('heads the page with its title, description and actions', () => {
        render(
            <PageHeader
                title="Posts"
                description="Every story of the magazine."
                actions={<Toolbar items={items} label="Actions" />}
            />,
        );
        expect(screen.getByRole('heading', { level: 1, name: 'Posts' })).toBeTruthy();
        expect(screen.getByText('Every story of the magazine.')).toBeTruthy();
        expect(screen.getByRole('group', { name: 'Actions' }).parentElement?.className).toBe('page-header-actions');
    });

    it("puts the page's filters under the title's row, across the header", () => {
        render(
            <PageHeader
                title="Dashboard"
                actions={<button>New post</button>}
                filters={<form aria-label="Filters" />}
            />,
        );
        const filters = screen.getByRole('form', { name: 'Filters' }).parentElement!;
        const row = screen.getByRole('heading', { level: 1 }).closest('.page-header-row')!;
        expect(filters.previousElementSibling).toBe(row);
        expect(row.contains(filters)).toBe(false);
    });
});

describe('Button', () => {
    const classes = (name: string) => screen.getByRole('button', { name }).className.split(' ');

    it('has a height, a text size and a fill under the pointer for each of its looks', () => {
        render(
            <>
                <Button>Save</Button>
                <Button variant="outline" size="sm">
                    Export
                </Button>
                <Button variant="ghost" size="lg" iconOnly aria-label="Close" />
                <Button variant="danger">Delete</Button>
                <Button variant="danger" tinted>
                    Delete the account
                </Button>
            </>,
        );
        expect(classes('Save')).toEqual(expect.arrayContaining(['h-control', 'bg-(--tone)', 'color-primary']));
        expect(classes('Export')).toEqual(
            expect.arrayContaining(['h-control-sm', 'text-sm', 'bg-card', 'hover:bg-accent']),
        );
        expect(classes('Close')).toEqual(expect.arrayContaining(['size-control-lg', 'hover:bg-accent']));
        expect(classes('Delete')).toEqual(expect.arrayContaining(['h-control', 'bg-(--tone)', 'color-danger']));
        expect(classes('Delete the account')).toEqual(expect.arrayContaining(['h-control', 'bg-destructive/10']));
    });

    it('keeps its name and its focus while what it started runs, and runs nothing twice', () => {
        const onClick = vi.fn();
        const { rerender } = render(
            <Button pending={false} onClick={onClick}>
                Export
            </Button>,
        );
        const button = screen.getByRole('button', { name: 'Export' });
        button.focus();
        rerender(
            <Button pending onClick={onClick}>
                Export
            </Button>,
        );
        fireEvent.click(button);
        expect(onClick).not.toHaveBeenCalled();
        expect(document.activeElement).toBe(button);
        expect(button.getAttribute('aria-busy')).toBe('true');
        expect(screen.getByRole('button', { name: 'Export' })).toBe(button);
    });

    it("draws an alert dialog's two answers", async () => {
        const onOpenChange = vi.fn();
        render(
            <AlertDialog open onOpenChange={onOpenChange}>
                <AlertDialogContent>
                    <AlertDialogTitle>Delete the post?</AlertDialogTitle>
                    <AlertDialogCancel>Cancel</AlertDialogCancel>
                    <AlertDialogAction variant="danger">Delete</AlertDialogAction>
                </AlertDialogContent>
            </AlertDialog>,
        );
        expect(classes('Cancel')).toEqual(expect.arrayContaining(['h-control', 'bg-card']));
        expect(classes('Delete')).toEqual(expect.arrayContaining(['h-control', 'color-danger']));
        fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
        expect(onOpenChange).toHaveBeenCalledWith(false, expect.anything());
    });
});

describe('ActionButton', () => {
    const classes = (name: string) => screen.getByRole('button', { name }).className.split(' ');

    it('fills a coloured button, outlines it with `outlined`, and draws one without a colour on the control surface', () => {
        render(
            <>
                <ActionButton color="success">Publish</ActionButton>
                <ActionButton color="danger" outlined>
                    Delete
                </ActionButton>
                <ActionButton>Export</ActionButton>
            </>,
        );
        expect(classes('Publish')).toEqual(expect.arrayContaining(['bg-(--tone)', 'color-success']));
        expect(classes('Delete')).toEqual(expect.arrayContaining(['border-(--tone)', 'bg-card', 'color-danger']));
        expect(classes('Export')).toEqual(expect.arrayContaining(['bg-card', 'dark:bg-transparent']));
        expect(classes('Export')).not.toContain('bg-background');
    });

    it("colours the text of a link and an icon alone, and a badge in its colour's tint", () => {
        render(
            <>
                <ActionButton view="link" color="danger">
                    Delete
                </ActionButton>
                <ActionButton view="iconButton" color="success" aria-label="Publish" />
                <ActionButton view="badge" color="warning">
                    Pending
                </ActionButton>
            </>,
        );
        for (const [name, color] of [
            ['Delete', 'color-danger'],
            ['Publish', 'color-success'],
        ]) {
            expect(classes(name)).toEqual(expect.arrayContaining(['text-(--tone-text)', color]));
            expect(classes(name)).not.toContain('bg-(--tone)');
        }
        expect(classes('Pending')).toEqual(expect.arrayContaining(['bg-(--tone-subtle)', 'color-warning']));
    });

    it("takes a row's height until it names a size, and a line of text's inside one", () => {
        render(
            <>
                <ActionButton>Row</ActionButton>
                <ActionButton size="md">Form</ActionButton>
                <ActionButton view="iconButton" size="lg" aria-label="Page" />
                <ActionButton size="md" inline>
                    Line
                </ActionButton>
            </>,
        );
        expect(classes('Row')).toContain('h-control-sm');
        expect(classes('Form')).toContain('h-control');
        expect(classes('Page')).toContain('size-control-lg');
        expect(classes('Line')).toEqual(expect.arrayContaining(['h-6', 'hit-area']));
    });

    it('carries the frozen hooks of its look and its colour, and lets the caller add classes', () => {
        render(
            <>
                <ActionButton color="primary">Save</ActionButton>
                <ActionButton color="danger" outlined className="ms-auto">
                    Delete
                </ActionButton>
                <ActionButton view="link">Edit</ActionButton>
                <ActionButton view="iconButton" aria-label="Copy" />
                <ActionButton view="badge">Draft</ActionButton>
            </>,
        );
        const hooks = (name: string) => {
            const button = screen.getByRole('button', { name });
            return [button.getAttribute('data-halogen-button'), button.getAttribute('data-halogen-color')];
        };
        expect(hooks('Save')).toEqual(['solid', 'primary']);
        expect(hooks('Delete')).toEqual(['outline', 'danger']);
        expect(hooks('Edit')).toEqual(['link', null]);
        expect(hooks('Copy')).toEqual(['icon', null]);
        expect(hooks('Draft')).toEqual(['badge', 'gray']);
        expect(classes('Delete')).toContain('ms-auto');
    });
});

describe('StatusBadge and Banner', () => {
    it("tint a state and a message in their colour's surfaces", () => {
        render(
            <>
                <StatusBadge color="warning">In review</StatusBadge>
                <Banner tone="danger" title="Not saved">
                    The post changed since you opened it.
                </Banner>
                <Banner tone="info">Drafts are private.</Banner>
            </>,
        );
        const badge = screen.getByText('In review').parentElement;
        expect(badge?.className).toContain('color-warning');
        expect(badge?.tagName).toBe('SPAN');
        // P72 audit 7: core's pattern draws the badge whole, as a small rounded rectangle, not the registry's pill.
        expect(badge?.className.split(' ')).toContain('status-badge');
        expect(badge?.hasAttribute('data-slot')).toBe(false);
        expect(badge?.hasAttribute('data-halogen-badge')).toBe(true);
        expect(badge?.getAttribute('data-halogen-color')).toBe('warning');
        expect(screen.getByRole('alert').textContent).toContain('Not saved');
        expect(screen.getByRole('status').className).toContain('color-info');
    });
});

describe('ResponsiveDialog', () => {
    it('is a dialog from sm up and a bottom sheet below it, with a close button in the panel’s language', async () => {
        render(
            <ResponsiveDialog open>
                <ResponsiveDialogContent>
                    <DialogTitle>Schedule</DialogTitle>
                </ResponsiveDialogContent>
            </ResponsiveDialog>,
        );
        expect((await screen.findByRole('dialog')).getAttribute('data-presentation')).toBe('dialog');
        // P72: on the line of a snug heading, as a sheet's close is, and 44 px under a coarse pointer.
        expect([...screen.getByRole('button', { name: 'Close' }).classList]).toEqual(
            expect.arrayContaining(['absolute', 'end-3', 'top-3', 'hit-area']),
        );
        cleanup();

        windowWidth(390);
        render(
            <ResponsiveDialog open>
                <ResponsiveDialogContent>
                    <DialogTitle>Schedule</DialogTitle>
                </ResponsiveDialogContent>
            </ResponsiveDialog>,
        );
        expect((await screen.findByRole('dialog')).getAttribute('data-presentation')).toBe('sheet');
    });

    it("covers the window's bottom while it is open as a sheet, so that a phone's toasts leave it room", async () => {
        const dialog = (open: boolean) => (
            <ResponsiveDialog open={open}>
                <ResponsiveDialogContent>
                    <DialogTitle>Rename</DialogTitle>
                </ResponsiveDialogContent>
            </ResponsiveDialog>
        );
        render(dialog(true));
        await screen.findByRole('dialog');
        expect(isWindowBottomCovered()).toBe(false);
        cleanup();

        windowWidth(390);
        const { rerender } = render(dialog(true));
        await screen.findByRole('dialog');
        expect(isWindowBottomCovered()).toBe(true);
        rerender(dialog(false));
        expect(isWindowBottomCovered()).toBe(false);
    });

    it('is a modal, whose buttons sit on its own surface rather than in a band', async () => {
        render(
            <ResponsiveDialog open>
                <ResponsiveDialogContent>
                    <DialogTitle>Schedule</DialogTitle>
                </ResponsiveDialogContent>
            </ResponsiveDialog>,
        );
        const dialog = await screen.findByRole('dialog');
        expect(dialog.classList).toContain('responsive-dialog');
        expect(dialog.classList).toContain('modal');
    });
});

describe('DialogContent', () => {
    it("closes with a button in the panel's language, which a dialog may leave out", async () => {
        const onOpenChange = vi.fn();
        const { rerender } = render(
            <Dialog open onOpenChange={onOpenChange}>
                <DialogContent>
                    <DialogTitle>Recovery codes</DialogTitle>
                </DialogContent>
            </Dialog>,
        );
        const dialog = await screen.findByRole('dialog', { name: 'Recovery codes' });
        expect(dialog.hasAttribute('data-halogen-modal')).toBe(true);
        const close = within(dialog).getByRole('button', { name: translations['layout.close'] });
        expect([...close.classList]).toEqual(expect.arrayContaining(['absolute', 'end-3', 'top-3', 'hit-area']));
        fireEvent.click(close);
        expect(onOpenChange.mock.calls[0][0]).toBe(false);

        rerender(
            <Dialog open>
                <DialogContent showCloseButton={false}>
                    <DialogTitle>Recovery codes</DialogTitle>
                </DialogContent>
            </Dialog>,
        );
        expect(within(screen.getByRole('dialog')).queryByRole('button')).toBeNull();
    });
});

describe('FilterButton and FilterChips', () => {
    it('counts the active filters after its label, as plain text in a button one control high', () => {
        const { rerender } = render(<FilterButton count={2} />);
        const button = screen.getByRole('button', { name: 'Filters 2' });
        expect(button.className.split(' ')).toContain('h-control');
        rerender(<FilterButton count={0} />);
        expect(screen.getByRole('button', { name: 'Filters' })).toBe(button);
    });

    it('lists each active filter as a chip, whose button removes it unless it stays', () => {
        const onRemove = vi.fn();
        render(
            <FilterChips
                chips={[
                    { key: 'status', label: 'Status: Draft', onRemove },
                    { key: 'desk', label: 'Desk: Rust', onRemove: null },
                ]}
            >
                <button type="button">Reset</button>
            </FilterChips>,
        );
        const list = screen.getByRole('list', { name: 'Filters' });
        expect(within(list).getAllByRole('listitem')).toHaveLength(2);
        expect(within(list).getAllByRole('button')).toHaveLength(1);
        fireEvent.click(within(list).getByRole('button', { name: 'Remove Status: Draft' }));
        expect(onRemove).toHaveBeenCalledOnce();
        expect(list.contains(screen.getByRole('button', { name: 'Reset' }))).toBe(false);
    });
});

describe('SelectionBar', () => {
    it('holds the count as a status, the offer to select every match and the button that clears the selection', () => {
        const onClear = vi.fn();
        const onSelect = vi.fn();
        render(
            <SelectionBar
                count="3 selected"
                label="Selected posts"
                selectAll={{ label: 'Select all 40 posts', onSelect }}
                actions={items}
                onClear={onClear}
            />,
        );
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        expect(within(bar).getByRole('status').textContent).toBe('3 selected');
        fireEvent.click(screen.getByRole('button', { name: 'Select all 40 posts' }));
        fireEvent.click(screen.getByRole('button', { name: 'Clear selection' }));
        expect(onSelect).toHaveBeenCalledOnce();
        expect(onClear).toHaveBeenCalledOnce();
        expect(bar.className.split(' ')).toContain('selection-bar');
        expect(screen.getByRole('button', { name: 'Clear selection' }).className.split(' ')).toContain(
            'size-control-sm',
        );
        expect(screen.getByRole('button', { name: 'Select all 40 posts' }).className.split(' ')).toEqual(
            expect.arrayContaining(['relative', 'hit-area', 'h-control-sm']),
        );
    });
});

describe('Section', () => {
    it('groups its content under its title, a level down inside another section', () => {
        render(
            <Section
                title="Publishing"
                description="When the post goes out."
                actions={<button type="button">Schedule</button>}
                footer={<button type="button">Save</button>}
            >
                <Section title="Embargo" headingLevel={3} variant="compact">
                    <p>Body</p>
                </Section>
            </Section>,
        );
        const section = screen.getByRole('group', { name: 'Publishing' });
        expect(section.hasAttribute('data-halogen-section')).toBe(true);
        expect(section.hasAttribute('data-variant')).toBe(false);
        expect(within(section).getByRole('heading', { level: 2, name: 'Publishing' })).toBeTruthy();
        expect(within(section).getByRole('heading', { level: 3, name: 'Embargo' })).toBeTruthy();
        expect(screen.getByRole('group', { name: 'Embargo' }).getAttribute('data-variant')).toBe('compact');
        const header = section.querySelector('[data-slot="section-header"]')!;
        expect(header.textContent).toContain('When the post goes out.');
        expect(header.contains(screen.getByRole('button', { name: 'Schedule' }))).toBe(true);
        const body = section.querySelector('[data-slot="section-body"]')!;
        expect(body.contains(screen.getByRole('button', { name: 'Save' }))).toBe(false);
    });

    it('hides its content from a toggle named by its title, and keeps the content mounted', async () => {
        const onOpenChange = vi.fn();
        render(
            <Section title="Publishing" collapsible onOpenChange={onOpenChange}>
                <input aria-label="Publish at" />
            </Section>,
        );
        const toggle = screen.getByRole('button', { name: 'Publishing' });
        const section = screen.getByRole('group', { name: 'Publishing' });
        expect(toggle.getAttribute('aria-expanded')).toBe('true');
        expect(section.getAttribute('data-halogen-state')).toBe('expanded');
        await act(async () => fireEvent.click(toggle));
        expect(onOpenChange).toHaveBeenCalledWith(false);
        expect(toggle.getAttribute('aria-expanded')).toBe('false');
        expect(section.getAttribute('data-halogen-state')).toBe('collapsed');
        expect(screen.getByLabelText('Publish at')).toBeTruthy();
    });

    it('takes another role, such as a landmark, under the same name', () => {
        render(
            <Section role="region" title="AI access">
                <p>Body</p>
            </Section>,
        );
        expect(screen.getByRole('region', { name: 'AI access' }).hasAttribute('data-halogen-section')).toBe(true);
        expect(screen.queryByRole('group', { name: 'AI access' })).toBeNull();
    });
});

describe('PopupSearch', () => {
    it("searches a popup's options in a field's look, apart from the popup's own slab", async () => {
        render(
            <Combobox<string> items={['news']} defaultOpen>
                <ComboboxTrigger>Category</ComboboxTrigger>
                <ComboboxContent>
                    <PopupSearch label="Search Category" placeholder="Search…" />
                    <ComboboxList>{(item: string) => item}</ComboboxList>
                </ComboboxContent>
            </Combobox>,
        );
        const search = await screen.findByRole('combobox', { name: 'Search Category' });
        expect(search.getAttribute('placeholder')).toBe('Search…');
        const group = search.closest('[data-slot="input-group"]')!;
        expect([...group.classList]).toEqual(expect.arrayContaining(['h-control', 'bg-card']));
        expect(group.parentElement?.getAttribute('data-slot')).not.toBe('combobox-content');
    });
});

describe('EmptyState', () => {
    it('takes a compact size, a heading of its level and what follows its actions', () => {
        render(
            <EmptyState
                size="compact"
                titleAs="h3"
                title="No messages"
                actions={<a href="/new">Write one</a>}
                end="End"
            />,
        );
        const state = screen.getByRole('heading', { name: 'No messages', level: 3 }).closest('.empty-state')!;
        expect(state.getAttribute('data-size')).toBe('compact');
        expect(state.lastChild?.textContent).toBe('End');
    });
});

describe('DescriptionList, EmptyState and StickyActionBar', () => {
    it('draw their parts', () => {
        render(
            <>
                <DescriptionList items={[{ key: 'author', label: 'Author', value: 'Ada' }]} />
                <EmptyState title="No posts" description="Write the first one." />
                <StickyActionBar>
                    <button type="button">Save</button>
                </StickyActionBar>
            </>,
        );
        expect(screen.getByRole('term').textContent).toBe('Author');
        expect(screen.getByRole('definition').textContent).toBe('Ada');
        expect(screen.getByRole('heading', { name: 'No posts' }).closest('[data-halogen-empty-state]')).not.toBeNull();
        const bar = screen.getByRole('button', { name: 'Save' }).parentElement!;
        expect(bar.className.split(' ')).toContain('sticky-action-bar');
        expect(bar.hasAttribute('data-sticky-action-bar')).toBe(true);
    });
});
