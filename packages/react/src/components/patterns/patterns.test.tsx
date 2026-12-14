// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, renderHook, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { DialogTitle } from '@/components/ui/dialog';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { ActionButton } from '@/components/patterns/action-button';
import { Banner } from '@/components/patterns/banner';
import { DescriptionList } from '@/components/patterns/description-list';
import { EmptyState } from '@/components/patterns/empty-state';
import { FilterTrigger } from '@/components/patterns/filter-trigger';
import { PageHeader } from '@/components/patterns/page-header';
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

// A window narrower than the theme's `width`, as `matchMedia` answers the theme's queries.
function windowBelow(width: string) {
    vi.spyOn(window, 'matchMedia').mockImplementation(
        (query) =>
            ({
                matches: query === `(width < ${width})`,
                media: query,
                addEventListener: () => {},
                removeEventListener: () => {},
            }) as unknown as MediaQueryList,
    );
}

const items: ToolbarItem[] = ['Publish', 'Schedule', 'Archive'].map((label) => ({
    key: label,
    control: <button type="button">{label}</button>,
    menuItem: <DropdownMenuItem>{label}</DropdownMenuItem>,
}));

describe('useIsBelow', () => {
    it("matches the window against the theme's breakpoint", () => {
        windowBelow('40rem');
        expect(renderHook(() => useIsBelow('sm')).result.current).toBe(true);
        expect(renderHook(() => useIsBelow('md')).result.current).toBe(false);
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
        expect(filters.className).toBe('page-header-filters');
        const row = screen.getByRole('heading', { level: 1 }).closest('.page-header-row')!;
        expect(filters.previousElementSibling).toBe(row);
        expect(row.contains(filters)).toBe(false);
    });
});

describe('ActionButton', () => {
    it("draws a schema colour through the colour map's role for its appearance", () => {
        render(
            <>
                <ActionButton color="success">Publish</ActionButton>
                <ActionButton color="danger" appearance="outline">
                    Delete
                </ActionButton>
            </>,
        );
        expect(screen.getByRole('button', { name: 'Publish' }).className).toContain('bg-success');
        expect(screen.getByRole('button', { name: 'Delete' }).className).toContain('border-danger');
    });

    it('draws an outline on the control surface, as the panel draws its own', () => {
        render(<ActionButton appearance="outline">Export</ActionButton>);
        const classes = screen.getByRole('button', { name: 'Export' }).className.split(' ');
        expect(classes).toEqual(expect.arrayContaining(['bg-card', 'dark:bg-transparent']));
        expect(classes).not.toContain('bg-background');
    });

    it('carries the frozen hooks of its appearance and its colour', () => {
        render(
            <ActionButton color="danger" appearance="outline">
                Delete
            </ActionButton>,
        );
        const button = screen.getByRole('button', { name: 'Delete' });
        expect(button.getAttribute('data-halogen-button')).toBe('outline');
        expect(button.getAttribute('data-halogen-color')).toBe('danger');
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
        expect(badge?.className).toContain('bg-warning-subtle');
        expect(badge?.tagName).toBe('SPAN');
        // P72 audit 7: core's pattern draws the badge whole, as a small rounded rectangle, not the registry's pill.
        expect(badge?.className.split(' ')).toContain('status-badge');
        expect(badge?.hasAttribute('data-slot')).toBe(false);
        expect(badge?.hasAttribute('data-halogen-badge')).toBe(true);
        expect(badge?.getAttribute('data-halogen-color')).toBe('warning');
        expect(screen.getByRole('alert').textContent).toContain('Not saved');
        expect(screen.getByRole('status').className).toContain('bg-info-subtle');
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

        windowBelow('40rem');
        render(
            <ResponsiveDialog open>
                <ResponsiveDialogContent>
                    <DialogTitle>Schedule</DialogTitle>
                </ResponsiveDialogContent>
            </ResponsiveDialog>,
        );
        expect((await screen.findByRole('dialog')).getAttribute('data-presentation')).toBe('sheet');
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

describe('FilterTrigger', () => {
    it('counts the active filters and lists each as a chip that removes it', () => {
        const onRemove = vi.fn();
        render(
            <FilterTrigger count={1} chips={[{ key: 'status', label: 'Status: Draft', onRemove }]}>
                <p>Form</p>
            </FilterTrigger>,
        );
        const trigger = screen.getByRole('button', { name: 'Filters 1' });
        // P72 audits 1 and 3: the count is text after the label, and the button is one control high.
        expect(trigger.querySelector('.filter-count')?.textContent).toBe('1');
        expect(trigger.className.split(' ')).toContain('h-control');
        fireEvent.click(screen.getByRole('button', { name: 'Remove Status: Draft' }));
        expect(onRemove).toHaveBeenCalledOnce();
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
                selectAll={{ label: 'Select all 40 posts matching', onSelect }}
                actions={items}
                onClear={onClear}
            />,
        );
        const bar = screen.getByRole('region', { name: 'Selected posts' });
        expect(within(bar).getByRole('status').textContent).toBe('3 selected');
        fireEvent.click(screen.getByRole('button', { name: 'Select all 40 posts matching' }));
        fireEvent.click(screen.getByRole('button', { name: 'Clear selection' }));
        expect(onSelect).toHaveBeenCalledOnce();
        expect(onClear).toHaveBeenCalledOnce();
        expect(bar.className.split(' ')).toContain('selection-bar');
        expect(screen.getByRole('button', { name: 'Clear selection' }).className.split(' ')).toContain(
            'size-control-sm',
        );
        expect(screen.getByRole('button', { name: 'Select all 40 posts matching' }).className.split(' ')).toEqual(
            expect.arrayContaining(['relative', 'hit-area', 'h-control-sm']),
        );
    });
});

describe('Section', () => {
    it('titles its content, and a collapsible one shows and hides it from its title', async () => {
        render(
            <Section title="Publishing" description="When the post goes out." collapsible variant="compact">
                <p>Body</p>
            </Section>,
        );
        const trigger = screen.getByRole('button', { name: 'Publishing' });
        expect(trigger.getAttribute('aria-expanded')).toBe('true');
        const section = trigger.closest('[data-halogen-section]');
        expect(section?.getAttribute('data-halogen-state')).toBe('expanded');
        expect(trigger.closest('section')?.getAttribute('data-variant')).toBe('compact');
        await act(async () => fireEvent.click(trigger));
        expect(trigger.getAttribute('aria-expanded')).toBe('false');
        expect(section?.getAttribute('data-halogen-state')).toBe('collapsed');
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
        // A scroll-state query styles the stuck bar's descendants, so its row is a child of its own.
        const row = screen.getByRole('button', { name: 'Save' }).parentElement!;
        expect(row.className.split(' ')).toContain('sticky-action-bar-row');
        expect(row.parentElement!.hasAttribute('data-sticky-action-bar')).toBe(true);
    });
});
