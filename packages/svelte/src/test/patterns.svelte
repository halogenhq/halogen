<script module lang="ts">
    import ActionButton, { type ActionButtonProps } from '@/components/patterns/action-button.svelte';
    import { AlertDialogAction, AlertDialogCancel, AlertDialogContent } from '@/components/patterns/alert-dialog';
    import Banner from '@/components/patterns/banner.svelte';
    import { Button } from '@/components/patterns/button';
    import DescriptionList from '@/components/patterns/description-list.svelte';
    import DialogContent from '@/components/patterns/dialog.svelte';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { FilterButton, FilterChips, type FilterChip } from '@/components/patterns/filter-button';
    import FormCard from '@/components/patterns/form-card.svelte';
    import { PageHeader } from '@/components/patterns/page-header';
    import PopupSearch from '@/components/patterns/popup-search.svelte';
    import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
    import { Section } from '@/components/patterns/section';
    import { Segment, Segmented } from '@/components/patterns/segmented';
    import SelectionBar from '@/components/patterns/selection-bar.svelte';
    import SheetContent from '@/components/patterns/sheet.svelte';
    import StatusBadge from '@/components/patterns/status-badge.svelte';
    import StickyActionBar from '@/components/patterns/sticky-action-bar.svelte';
    import { NameTip, Reason, SharedTips, Tip } from '@/components/patterns/tip';
    import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
    import { AlertDialog, AlertDialogTitle } from '@/components/ui/alert-dialog';
    import { Combobox, ComboboxContent, ComboboxList, ComboboxTrigger } from '@/components/ui/combobox';
    import { Dialog, DialogTitle } from '@/components/ui/dialog';
    import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
    import { Sheet, SheetTitle } from '@/components/ui/sheet';

    export {
        actionButtons,
        actionToolbar,
        alertDialog,
        aside,
        badges,
        collapsible,
        dialog,
        filterButton,
        filterChips,
        headerWith,
        headings,
        heldResponsive,
        nested,
        parts,
        pendingButton,
        popupSearch,
        region,
        responsive,
        segments,
        selection,
        sheet,
        tips,
        toolbar,
    };
</script>

{#snippet control(item: ToolbarItem)}<button type="button">{item.key}</button>{/snippet}
{#snippet menuItem(item: ToolbarItem)}<DropdownMenuItem>{item.key}</DropdownMenuItem>{/snippet}
{#snippet edit()}<button type="button">Edit</button>{/snippet}
{#snippet remove()}<DropdownMenuItem>Delete</DropdownMenuItem>{/snippet}
{#snippet save()}<button type="button">Save</button>{/snippet}

{#snippet toolbar(items: ToolbarItem[])}
    <Toolbar {items} {control} {menuItem} label="Post actions" />
{/snippet}

{#snippet actionToolbar({ items, hasPrimary }: { items: ToolbarItem[]; hasPrimary: boolean })}
    <Toolbar
        {items}
        {control}
        {menuItem}
        primary={hasPrimary ? edit : undefined}
        menuEnd={remove}
        label="Post actions"
    />
{/snippet}

{#snippet headings(items: ToolbarItem[])}
    <PageHeader title="Posts" description="Every story of the magazine.">
        {#snippet actions()}<Toolbar {items} {control} {menuItem} label="Actions" />
            <div popover="manual"></div>{/snippet}
    </PageHeader>
{/snippet}

{#snippet headerWith(hasActions: boolean)}
    {#snippet actions()}<button type="button">New post</button>{/snippet}
    <PageHeader title="Dashboard" actions={hasActions ? actions : undefined}>
        {#snippet filters()}<form aria-label="Filters"></form>{/snippet}
    </PageHeader>
{/snippet}

{#snippet pendingButton({ pending, onclick }: { pending: boolean; onclick: () => void })}
    <Button {pending} {onclick}>Export</Button>
{/snippet}

{#snippet alertDialog(onOpenChange: (open: boolean) => void)}
    <AlertDialog open {onOpenChange}>
        <AlertDialogContent>
            <AlertDialogTitle>Delete the post?</AlertDialogTitle>
            <AlertDialogCancel>Cancel</AlertDialogCancel>
            <AlertDialogAction variant="destructive">Delete</AlertDialogAction>
        </AlertDialogContent>
    </AlertDialog>
{/snippet}

{#snippet actionButtons(buttons: Record<string, ActionButtonProps>)}
    {#each Object.entries(buttons) as [name, props] (name)}
        <ActionButton {...props} aria-label={name}>{name}</ActionButton>
    {/each}
{/snippet}

{#snippet badges()}
    <StatusBadge color="warning">In review</StatusBadge>
    <Banner tone="danger" title="Not saved">The post has changed. Reload and try again.</Banner>
    <Banner tone="info">Drafts are private.</Banner>
{/snippet}

{#snippet responsive(open: boolean)}
    <ResponsiveDialog {open}>
        <ResponsiveDialogContent><DialogTitle>Schedule</DialogTitle></ResponsiveDialogContent>
    </ResponsiveDialog>
{/snippet}

{#snippet heldResponsive(held: { open: boolean })}
    <ResponsiveDialog bind:open={() => held.open, (open) => (held.open = open)}>
        <ResponsiveDialogContent><DialogTitle>Schedule</DialogTitle></ResponsiveDialogContent>
    </ResponsiveDialog>
{/snippet}

{#snippet dialog({
    showCloseButton,
    onOpenChange,
}: {
    showCloseButton?: boolean;
    onOpenChange?: (open: boolean) => void;
})}
    <Dialog open {onOpenChange}>
        <DialogContent {showCloseButton}><DialogTitle>Recovery codes</DialogTitle></DialogContent>
    </Dialog>
{/snippet}

{#snippet sheet(onOpenChange: (open: boolean) => void)}
    <Sheet open {onOpenChange}>
        <SheetContent><SheetTitle>Filters</SheetTitle></SheetContent>
    </Sheet>
{/snippet}

{#snippet filterButton(count: number)}<FilterButton {count} />{/snippet}

{#snippet filterChips(chips: FilterChip[])}
    <FilterChips {chips}>
        {#snippet editor(chip, label)}
            {#if chip.key === 'title'}<button type="button">{chip.label}</button>{:else}{@render label()}{/if}
        {/snippet}
        <button type="button">Reset</button>
    </FilterChips>
{/snippet}

{#snippet selection({ onSelectAll, onClear }: { onSelectAll: () => void; onClear: () => void })}
    <SelectionBar
        count="3 selected"
        label="Selected posts"
        selectAll="Select all 40 posts"
        {onSelectAll}
        actions={[{ key: 'Publish' }]}
        {control}
        {menuItem}
        {onClear}
    />
{/snippet}

{#snippet nested()}
    <Section title="Publishing" description="When the post goes out." footer={save}>
        {#snippet actions()}<button type="button">Schedule</button>{/snippet}
        <Section title="Embargo" headingLevel={3} variant="compact"><p>Body</p></Section>
    </Section>
{/snippet}

{#snippet collapsible(onOpenChange: (open: boolean) => void)}
    <Section title="Publishing" collapsible {onOpenChange}><input aria-label="Publish at" /></Section>
{/snippet}

{#snippet aside(isInCard: boolean)}
    {#snippet section()}
        <Section title="Account" aside footer={save}><input aria-label="Name" /></Section>
    {/snippet}
    {#snippet footer()}{/snippet}
    {#if isInCard}<FormCard {footer}>{@render section()}</FormCard>{:else}{@render section()}{/if}
{/snippet}

{#snippet region()}<Section role="region" title="AI access"><p>Body</p></Section>{/snippet}

{#snippet popupSearch()}
    <Combobox items={['news']} defaultOpen>
        <ComboboxTrigger>Category</ComboboxTrigger>
        <ComboboxContent>
            <PopupSearch label="Search Category" placeholder="Search…" />
            <ComboboxList />
        </ComboboxContent>
    </Combobox>
{/snippet}

{#snippet parts()}
    <DescriptionList items={[{ key: 'author', label: 'Author', value: 'Ada' }]} />
    <DescriptionList items={[{ key: 'desk', label: 'Desk' }]}>
        {#snippet value(item)}<b>{item.key}</b>{/snippet}
    </DescriptionList>
    <EmptyState size="compact" titleAs="h3" title="No messages">
        {#snippet actions()}<a href="/new">Write one</a>{/snippet}
        {#snippet end()}<i>End</i>{/snippet}
    </EmptyState>
    <StickyActionBar>{@render save()}</StickyActionBar>
{/snippet}

{#snippet segments({ value, onValueChange }: { value: string; onValueChange: (value: string) => void })}
    <Segmented {value} {onValueChange} aria-label="Layout">
        <Segment value="table">Table</Segment>
        <Segment value="grid">Grid</Segment>
    </Segmented>
{/snippet}

{#snippet tips(isShared: boolean)}
    {#snippet all()}
        <Tip text="Written by hand">Origin</Tip>
        <NameTip name="Copy" keys="mod+c">
            {#snippet render({ props })}<button {...props}><i>c</i></button>{/snippet}
        </NameTip>
        <Reason text="The post is locked">Publish</Reason>
    {/snippet}
    {#if isShared}<SharedTips>{@render all()}</SharedTips>{:else}{@render all()}{/if}
{/snippet}
