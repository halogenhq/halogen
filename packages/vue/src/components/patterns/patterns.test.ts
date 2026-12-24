// @vitest-environment jsdom
import { isWindowBottomCovered } from '@halogenhq/core';
import translations from '@halogenhq/core/lang/en.json';
import { fireEvent, screen, within } from '@testing-library/vue';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { defineComponent, nextTick, reactive, ref, type Component } from 'vue';
import ActionButton from '@/components/patterns/action-button.vue';
import * as alertDialog from '@/components/patterns/alert-dialog';
import Banner from '@/components/patterns/banner.vue';
import { Button } from '@/components/patterns/button';
import DescriptionList from '@/components/patterns/description-list.vue';
import DialogContent from '@/components/patterns/dialog.vue';
import EmptyState from '@/components/patterns/empty-state.vue';
import { FilterButton, FilterChips } from '@/components/patterns/filter-button';
import FormCard from '@/components/patterns/form-card.vue';
import { PageHeader, providePageDock, usePageDock } from '@/components/patterns/page-header';
import InPageHeader from '@/components/patterns/page-header/in-page-header.vue';
import PopupSearch from '@/components/patterns/popup-search.vue';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import { Section } from '@/components/patterns/section';
import { Segment, Segmented } from '@/components/patterns/segmented';
import SelectionBar from '@/components/patterns/selection-bar.vue';
import SheetContent from '@/components/patterns/sheet.vue';
import StatusBadge from '@/components/patterns/status-badge.vue';
import StickyActionBar from '@/components/patterns/sticky-action-bar.vue';
import { NameTip, Reason, SharedTips, Tip } from '@/components/patterns/tip';
import { fittingCount, takenWidth, Toolbar } from '@/components/patterns/toolbar';
import { AlertDialog, AlertDialogTitle } from '@/components/ui/alert-dialog';
import { Combobox, ComboboxContent, ComboboxList, ComboboxTrigger } from '@/components/ui/combobox';
import { Dialog, DialogTitle } from '@/components/ui/dialog';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { Sheet, SheetTitle } from '@/components/ui/sheet';
import { renderTemplate as draw } from '@/test/render';

afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

function windowWidth(px: number) {
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(px);
}

const button = (name: string) => screen.getByRole('button', { name });
const items = ['Publish', 'Schedule', 'Archive'].map((key) => ({ key }));

const ACTIONS = `
    <template #control="{ item }"><button type="button">{{ item.key }}</button></template>
    <template #menuItem="{ item }"><DropdownMenuItem>{{ item.key }}</DropdownMenuItem></template>`;
const toolbar = { Toolbar, DropdownMenuItem, PageHeader };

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
        draw(`<Toolbar :items="items" label="Post actions">${ACTIONS}</Toolbar>`, toolbar, () => ({ items }));
        await nextTick();
        expect(outOfRow()).toEqual([false, true, true]);
        expect(button('Archive').closest('[inert]')).toBeTruthy();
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
        const shown = ref(items);
        draw(`<Toolbar :items="shown" label="Post actions">${ACTIONS}</Toolbar>`, toolbar, () => ({ shown }));
        expect(outOfRow()).toEqual([false, false, false]);
        measure.mockClear();
        shown.value = items.map((item) => ({ ...item }));
        await nextTick();
        expect(measure).not.toHaveBeenCalled();

        width = 60;
        resized();
        await nextTick();
        expect(outOfRow()).toEqual([false, true, true]);
        shown.value = items.slice(1);
        await nextTick();
        await nextTick();
        expect(outOfRow()).toEqual([false, false]);
    });

    it('keeps the room of its primary control and of a menu that has entries of its own first', async () => {
        layout(200, (element) => (isMore(element) ? 30 : element.hasAttribute('data-toolbar-primary') ? 60 : 40));
        draw(
            `<Toolbar :items="items" label="Post actions">${ACTIONS}
                <template #primary><button type="button">Edit</button></template>
                <template #menuEnd><DropdownMenuItem>Delete</DropdownMenuItem></template>
            </Toolbar>`,
            toolbar,
            () => ({ items }),
        );
        await nextTick();
        // 200 less the primary (60) and the "More" button (30) with their gaps leaves room for two of the three.
        expect(outOfRow()).toEqual([false, false, true]);
        expect(screen.getByRole('group', { name: 'Post actions' }).lastElementChild?.textContent).toBe('Edit');
        expect(button('More').closest('[data-overflow]')).toBeNull();
    });

    it('ends its "More" menu with its own entries, apart from the controls out of the row', async () => {
        layout(100, (element) => (isMore(element) ? 30 : 40));
        draw(
            `<Toolbar ref="bar" :items="items">${ACTIONS}
                <template #menuEnd><DropdownMenuItem>Delete</DropdownMenuItem></template>
            </Toolbar>`,
            toolbar,
            () => ({ items }),
        );
        await nextTick();
        await fireEvent.click(button('More'));
        const menu = await screen.findByRole('menu');
        expect(
            [...menu.querySelectorAll('[role="menuitem"], [role="separator"]')].map(
                (item) => item.textContent.trim() || '—',
            ),
        ).toEqual(['Schedule', 'Archive', '—', 'Delete']);
    });
});

describe('PageHeader', () => {
    it("heads the page with its title, description and actions, and puts the page's filters under their row", () => {
        draw(
            `<PageHeader title="Posts" description="Every story.">
                <template #actions><button>New post</button></template>
                <template #filters><form aria-label="Filters" /></template>
            </PageHeader>`,
            toolbar,
        );
        const row = screen.getByRole('heading', { level: 1, name: 'Posts' }).parentElement!;
        const filters = screen.getByRole('form', { name: 'Filters' });
        expect(screen.getByText('Every story.')).toBeTruthy();
        expect(row.contains(button('New post'))).toBe(true);
        expect(row.contains(filters)).toBe(false);
        expect(row.compareDocumentPosition(filters)).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
    });

    it("leaves the title what a toolbar takes less than its share of the row, without an action's open dialog", () => {
        layout(500, (element) => (element.hasAttribute('popover') ? 1280 : isMore(element) ? 36 : 90));
        draw(
            `<PageHeader title="Posts"><template #actions>
                <Toolbar :items="items">${ACTIONS}</Toolbar><div popover="manual" />
            </template></PageHeader>`,
            toolbar,
            () => ({ items }),
        );
        const row = screen.getByRole('heading', { level: 1 }).parentElement!;
        expect(row.style.getPropertyValue('--actions-width')).toBe('127px');
    });
});

it("counts a phone's actions as docked until the last of those that dock leaves", async () => {
    windowWidth(390);
    let dock!: ReturnType<typeof providePageDock>;
    const Holder = defineComponent({ setup: () => ({ place: usePageDock(true) }), template: '<i />' });
    const held = ref(['header', 'form']);
    draw('<InPageHeader><Holder v-for="name in held" :key="name" /></InPageHeader>', { InPageHeader, Holder }, () => {
        dock = providePageDock();
        return { held };
    });
    await nextTick();
    expect(dock.isDocked.value).toBe(true);
    held.value = ['form'];
    await nextTick();
    expect(dock.isDocked.value).toBe(true);
    held.value = [];
    await nextTick();
    expect(dock.isDocked.value).toBe(false);
});

describe('Button', () => {
    it('keeps its name and its focus while what it started runs, and runs nothing twice', async () => {
        const run = vi.fn();
        const pending = ref(false);
        draw('<Button :pending="pending" @click="run">Export</Button>', { Button }, () => ({ pending, run }));
        const exporter = button('Export');
        expect(exporter.hasAttribute('aria-busy')).toBe(false);
        exporter.focus();
        pending.value = true;
        await nextTick();
        await fireEvent.click(exporter);
        expect(run).not.toHaveBeenCalled();
        expect(document.activeElement).toBe(exporter);
        expect(exporter.getAttribute('aria-busy')).toBe('true');
        expect(button('Export')).toBe(exporter);
        expect(exporter.querySelector('svg')?.hasAttribute('role')).toBe(false);
    });

    it("draws an alert dialog's two answers", async () => {
        const change = vi.fn();
        draw(
            `<AlertDialog open @open-change="change"><AlertDialogContent>
                <AlertDialogTitle>Delete the post?</AlertDialogTitle>
                <AlertDialogCancel>Cancel</AlertDialogCancel>
                <AlertDialogAction variant="destructive">Delete</AlertDialogAction>
            </AlertDialogContent></AlertDialog>`,
            { AlertDialog, AlertDialogTitle, ...alertDialog },
            () => ({ change }),
        );
        expect(button('Delete').className, 'the one that destroys is filled').toContain('bg-(--tone)');
        await fireEvent.click(button('Cancel'));
        expect(change).toHaveBeenCalledWith(false, expect.anything());
    });
});

describe('ActionButton', () => {
    const classes = (name: string) => button(name).className.split(' ');

    it('fills a coloured button in its tone, outlines it with `outlined`, and leaves one without a colour alone', () => {
        draw(
            `<ActionButton color="success">Publish</ActionButton>
            <ActionButton color="danger" outlined class="ms-auto">Delete</ActionButton>
            <ActionButton>Export</ActionButton>`,
            { ActionButton },
        );
        expect(classes('Publish')).toEqual(expect.arrayContaining(['bg-(--tone)', 'color-success']));
        expect(classes('Delete')).toEqual(expect.arrayContaining(['border-(--tone)/50', 'color-danger', 'ms-auto']));
        expect(classes('Export').some((name) => name.startsWith('color-'))).toBe(false);
    });

    it("colours the text of a link and an icon alone, and a badge in its colour's tint", () => {
        draw(
            `<ActionButton view="link" color="danger">Delete</ActionButton>
            <ActionButton view="iconButton" color="success" aria-label="Publish" />
            <ActionButton view="badge" color="warning">Pending</ActionButton>`,
            { ActionButton },
        );
        for (const [name, color] of [
            ['Delete', 'color-danger'],
            ['Publish', 'color-success'],
        ]) {
            expect(classes(name)).toEqual(expect.arrayContaining(['text-(--tone-text)', color]));
            expect(classes(name)).not.toContain('bg-(--tone)');
        }
        expect(classes('Pending')).toEqual(expect.arrayContaining(['bg-(--tone)/10', 'color-warning']));
    });

    it("carries its frozen hooks, and takes a row's height until it names a size", () => {
        draw(
            `<ActionButton color="primary">Save</ActionButton>
            <ActionButton color="danger" outlined size="md">Delete</ActionButton>
            <ActionButton view="link" size="md" inline>Edit</ActionButton>
            <ActionButton view="iconButton" size="lg" aria-label="Copy" />
            <ActionButton view="badge">Draft</ActionButton>`,
            { ActionButton },
        );
        const hooks = (name: string) =>
            ['data-halogen-button', 'data-halogen-color', 'data-size'].map((hook) => button(name).getAttribute(hook));
        expect(hooks('Save')).toEqual(['solid', 'primary', 'sm']);
        expect(hooks('Delete')).toEqual(['outline', 'danger', 'default']);
        expect(hooks('Edit')).toEqual(['link', null, 'xs']);
        expect(hooks('Copy')).toEqual(['icon', null, 'icon-lg']);
        expect(hooks('Draft')).toEqual(['badge', 'gray', 'xs']);
    });
});

it("tints a state and a message in their colour's surfaces", () => {
    draw(
        `<StatusBadge color="warning">In review</StatusBadge>
        <Banner tone="danger" title="Not saved">Reload and try again.</Banner>
        <Banner tone="info">Drafts are private.</Banner>`,
        { StatusBadge, Banner },
    );
    const badge = screen.getByText('In review').parentElement!;
    expect(badge.className).toContain('color-warning');
    expect(badge.hasAttribute('data-halogen-badge')).toBe(true);
    expect(badge.getAttribute('data-halogen-color')).toBe('warning');
    expect(screen.getByRole('alert').textContent).toContain('Not saved');
    expect(screen.getByRole('status').className).toContain('color-info');
});

describe('the dialogs', () => {
    const parts = { ResponsiveDialog, ResponsiveDialogContent, Dialog, DialogContent, DialogTitle };
    const responsive = (open: { value: boolean }) =>
        draw(
            `<ResponsiveDialog :open="open.value"><ResponsiveDialogContent>
                <DialogTitle>Schedule</DialogTitle>
            </ResponsiveDialogContent></ResponsiveDialog>`,
            parts,
            () => ({ open }),
        );

    it('are a dialog from sm up, and below it a bottom sheet that covers the window’s bottom', async () => {
        const { unmount } = responsive({ value: true });
        expect((await screen.findByRole('dialog')).getAttribute('data-presentation')).toBe('dialog');
        expect(button('Close')).toBeTruthy();
        expect(isWindowBottomCovered()).toBe(false);
        unmount();

        windowWidth(390);
        const open = reactive({ value: false });
        responsive(open);
        await nextTick();
        open.value = true;
        expect((await screen.findByRole('dialog')).getAttribute('data-presentation')).toBe('sheet');
        expect(isWindowBottomCovered()).toBe(true);
        open.value = false;
        await nextTick();
        expect(isWindowBottomCovered()).toBe(false);
    });

    it('tell the parent that holds a responsive dialog open that the user closes it', async () => {
        const open = ref(true);
        draw(
            `<ResponsiveDialog v-model:open="open"><ResponsiveDialogContent>
                <DialogTitle>Schedule</DialogTitle>
            </ResponsiveDialogContent></ResponsiveDialog>`,
            parts,
            () => ({ open }),
        );
        await screen.findByRole('dialog');
        await userEvent.click(button('Close'));
        expect(open.value).toBe(false);
        open.value = true;
        await screen.findByRole('dialog');
        await userEvent.keyboard('{Escape}');
        expect(open.value).toBe(false);
    });

    it('mount open on a phone as a sheet', async () => {
        windowWidth(390);
        responsive({ value: true });
        expect((await screen.findByRole('dialog')).getAttribute('data-presentation')).toBe('sheet');
    });

    it("close with a button in the panel's language, which a dialog may leave out", async () => {
        const change = vi.fn();
        const showClose = ref(true);
        draw(
            `<Dialog open @open-change="change"><DialogContent :show-close-button="showClose">
                <DialogTitle>Recovery codes</DialogTitle>
            </DialogContent></Dialog>`,
            parts,
            () => ({ change, showClose }),
        );
        const dialog = await screen.findByRole('dialog', { name: 'Recovery codes' });
        expect(dialog.hasAttribute('data-halogen-modal')).toBe(true);
        await fireEvent.click(within(dialog).getByRole('button', { name: translations['layout.close'] }));
        expect(change.mock.calls[0][0]).toBe(false);
        showClose.value = false;
        await nextTick();
        expect(within(dialog).queryByRole('button')).toBeNull();
    });

    it('draw a sheet with the same button', async () => {
        draw('<Sheet open><SheetContent><SheetTitle>Notes</SheetTitle></SheetContent></Sheet>', {
            Sheet,
            SheetContent,
            SheetTitle,
        });
        const sheet = await screen.findByRole('dialog', { name: 'Notes' });
        expect(sheet.hasAttribute('data-halogen-sheet')).toBe(true);
        expect(within(sheet).getAllByRole('button', { name: 'Close' })).toHaveLength(1);
    });
});

describe('the filters', () => {
    it('counts the active ones after the label', async () => {
        const count = ref(2);
        draw('<FilterButton :count="count" />', { FilterButton }, () => ({ count }));
        const filters = button('Filters 2');
        count.value = 0;
        await nextTick();
        expect(button('Filters')).toBe(filters);
    });

    it('lists each as a chip, whose button removes it unless it stays, and which a slot may open', async () => {
        const onRemove = vi.fn();
        const chips = [
            { key: 'status', label: 'Status: Draft', onRemove },
            { key: 'desk', label: 'Desk: Rust', onRemove: null },
        ];
        draw(
            `<FilterChips :chips="chips">
                <template #editor="{ chip }"><i v-if="chip.key === 'desk'">Edit {{ chip.label }}</i></template>
                <button type="button">Reset</button>
            </FilterChips>`,
            { FilterChips },
            () => ({ chips }),
        );
        const list = screen.getByRole('list', { name: 'Filters' });
        expect(
            within(list)
                .getAllByRole('listitem')
                .map((item) => item.textContent),
        ).toEqual(['Status: Draft', 'Edit Desk: Rust']);
        expect(within(list).getAllByRole('button')).toHaveLength(1);
        await fireEvent.click(within(list).getByRole('button', { name: 'Remove Status: Draft' }));
        expect(onRemove).toHaveBeenCalledOnce();
        expect(list.contains(button('Reset'))).toBe(false);
    });
});

it('holds a selection’s count as a status, the offer to select every match and the button that clears it', async () => {
    const [clear, selectAll] = [vi.fn(), vi.fn()];
    draw(
        `<SelectionBar count="3 selected" label="Selected posts" select-all="Select all 40 posts" :actions="items"
            @select-all="selectAll" @clear="clear">${ACTIONS}</SelectionBar>`,
        { SelectionBar, DropdownMenuItem },
        () => ({ items, clear, selectAll }),
    );
    const bar = screen.getByRole('region', { name: 'Selected posts' });
    expect(within(bar).getByRole('status').textContent).toBe('3 selected');
    await fireEvent.click(button('Select all 40 posts'));
    await fireEvent.click(button('Clear selection'));
    expect(selectAll).toHaveBeenCalledOnce();
    expect(clear).toHaveBeenCalledOnce();
});

describe('Section', () => {
    const parts = { Section, FormCard };

    it('groups its content under its title, a level down inside another section', () => {
        draw(
            `<Section title="Publishing" description="When the post goes out.">
                <template #actions><button type="button">Schedule</button></template>
                <template #footer><button type="button">Save</button></template>
                <Section title="Embargo" :heading-level="3" variant="compact"><p>Body</p></Section>
            </Section>
            <Section role="region" title="AI access"><p>Body</p></Section>`,
            parts,
        );
        const section = screen.getByRole('group', { name: 'Publishing' });
        expect(section.hasAttribute('data-halogen-section')).toBe(true);
        expect(within(section).getByRole('heading', { level: 2, name: 'Publishing' })).toBeTruthy();
        expect(within(section).getByRole('heading', { level: 3, name: 'Embargo' })).toBeTruthy();
        const header = section.querySelector('[data-slot="card-header"]')!;
        expect(header.textContent).toContain('When the post goes out.');
        expect(header.contains(button('Schedule'))).toBe(true);
        expect(section.querySelector('[data-slot="card-content"]')!.contains(button('Save'))).toBe(false);
        expect(screen.getByRole('region', { name: 'AI access' }).hasAttribute('data-halogen-section')).toBe(true);
    });

    it('hides its content from a toggle named by its title, and keeps the content mounted', async () => {
        const change = vi.fn();
        draw(
            `<Section title="Publishing" collapsible @update:open="change"><input aria-label="Publish at" /></Section>`,
            parts,
            () => ({ change }),
        );
        const toggle = button('Publishing');
        const section = screen.getByRole('group', { name: 'Publishing' });
        expect(toggle.getAttribute('aria-expanded')).toBe('true');
        expect(section.getAttribute('data-halogen-state')).toBe('expanded');
        await fireEvent.click(toggle);
        expect(change).toHaveBeenCalledExactlyOnceWith(false);
        expect(toggle.getAttribute('aria-expanded')).toBe('false');
        expect(section.getAttribute('data-halogen-state')).toBe('collapsed');
        expect(screen.getByLabelText('Publish at')).toBeTruthy();
    });

    it("sets an aside's title on the page beside its card, and in a card that holds it already", () => {
        const section = `<Section title="Account" aside>
            <template #footer><button type="button">Save</button></template><input aria-label="Name" />
        </Section>`;
        const cardOf = (element: HTMLElement) => element.closest('[data-halogen-card]');
        const heading = () => screen.getByRole('heading', { name: 'Account' });
        const { unmount } = draw(section, parts);
        expect(cardOf(heading())).toBeNull();
        expect(cardOf(screen.getByLabelText('Name'))).not.toBeNull();
        expect(cardOf(button('Save'))).toBe(cardOf(screen.getByLabelText('Name')));
        unmount();
        draw(`<FormCard>${section}</FormCard>`, parts);
        expect(cardOf(heading())).not.toBeNull();
        expect(cardOf(heading())).toBe(cardOf(screen.getByLabelText('Name')));
    });
});

it("searches a popup's options from a named field", async () => {
    draw(
        `<Combobox :items="['news']" default-open>
            <ComboboxTrigger>Category</ComboboxTrigger>
            <ComboboxContent><PopupSearch label="Search Category" placeholder="Search…" /><ComboboxList /></ComboboxContent>
        </Combobox>`,
        { Combobox, ComboboxTrigger, ComboboxContent, ComboboxList, PopupSearch } as Record<string, Component>,
    );
    const search = await screen.findByRole('combobox', { name: 'Search Category' });
    expect(search.getAttribute('placeholder')).toBe('Search…');
    expect(screen.queryByRole('button', { name: /open/i })).toBeNull();
});

it('chooses one of a set, which a second press keeps', async () => {
    const pick = vi.fn();
    draw(
        `<Segmented value="list" aria-label="View" @update:value="pick">
            <Segment value="list">List</Segment><Segment value="cards">Cards</Segment>
        </Segmented>`,
        { Segmented, Segment },
        () => ({ pick }),
    );
    await fireEvent.click(screen.getByText('List'));
    expect(pick).not.toHaveBeenCalled();
    await fireEvent.click(screen.getByText('Cards'));
    expect(pick).toHaveBeenCalledExactlyOnceWith('cards');
});

it('draws a list of terms, an empty state and a sticky bar', () => {
    draw(
        `<DescriptionList :items="[{ key: 'author', label: 'Author', value: 'Ada' }]" />
        <EmptyState size="compact" title-as="h3" title="No messages" description="Write the first one.">
            <template #actions><a href="/new">Write one</a></template><template #end>End</template>
        </EmptyState>
        <StickyActionBar><button type="button">Save</button></StickyActionBar>`,
        { DescriptionList, EmptyState, StickyActionBar },
    );
    expect(screen.getByRole('term').textContent).toBe('Author');
    expect(screen.getByRole('definition').textContent).toBe('Ada');
    const heading = screen.getByRole('heading', { name: 'No messages', level: 3 });
    expect(heading.closest('[data-halogen-empty-state]')!.textContent?.endsWith('End')).toBe(true);
    expect(button('Save').closest('[data-sticky-action-bar]')!.classList).toContain('sticky-action-bar');
});

describe('the tips', () => {
    const parts = { SharedTips, Tip, NameTip, Reason, Button };
    const tips = `
        <NameTip name="Copy" keys="mod+c">
            <template #render="{ props, children }"><Button v-bind="props"><component :is="children" /></Button></template>
        </NameTip>
        <Tip text="Two weeks ago" class="underline">
            <template #render="{ props, children }"><a href="/due" v-bind="props"><component :is="children" /></a></template>
            1 May
        </Tip>
        <Tip text="Draft" type="label"><i /></Tip>
        <Reason text="Only an editor publishes."><i>Publish</i></Reason>`;

    it.each([
        ['alone', tips],
        ['sharing one tooltip', `<SharedTips>${tips}</SharedTips>`],
    ])('name an icon with its shortcut and describe a text, %s', async (_, template) => {
        draw(template, parts);
        await nextTick();
        const copy = button('Copy');
        expect(copy.getAttribute('aria-keyshortcuts')).toMatch(/C$/i);
        expect(copy.hasAttribute('aria-describedby')).toBe(false);
        expect(button('Draft')).toBeTruthy();
        const publish = button('Publish');
        expect(document.getElementById(publish.getAttribute('aria-describedby')!)!.textContent).toBe(
            'Only an editor publishes.',
        );
        const date = screen.getByText('1 May');
        expect(date.tagName).toBe('A');
        expect(date.classList).toContain('underline');
        await userEvent.hover(date);
        expect((await screen.findByRole('tooltip')).textContent).toContain('Two weeks ago');
    });
});
