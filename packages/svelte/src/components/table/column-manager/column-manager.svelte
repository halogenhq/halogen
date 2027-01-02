<script lang="ts">
    import {
        foldSearch,
        orderedColumns,
        sameLayout,
        withMoved,
        withOrder,
        withPinned,
        withVisibility,
        withWidth,
        type Column,
        type TableLayout,
    } from '@halogenhq/core';
    import PinIcon from '@lucide/svelte/icons/pin';
    import SearchIcon from '@lucide/svelte/icons/search';
    import { tick } from 'svelte';
    import { SortableHandle, SortableInstructions, SortableItem, SortableList } from '@/components/fields/sortable';
    import { Button } from '@/components/patterns/button';
    import { Checkbox } from '@/components/ui/checkbox';
    import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
    import { Label } from '@/components/ui/label';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import ColumnOptions from './column-options.svelte';

    // As many columns as a list shows without a search.
    const SEARCHED_FROM = 10;

    const PLACE = 'flex min-h-8 items-center gap-2 rounded-md px-1 has-[label:hover]:bg-muted';

    // The columns in the table's order, which each change lays out at once.
    let {
        columns,
        layout,
        defaultLayout,
        measure,
        title,
        onLayout,
    }: {
        columns: Column[];
        layout: TableLayout;
        // What Reset returns to.
        defaultLayout: TableLayout;
        // Pinning a column keeps the width it renders at.
        measure: (id: string) => number | undefined;
        // The table keeps the column that names each row after the pinned ones while the viewer doesn't pin it.
        title?: string;
        onLayout: (layout: TableLayout) => void;
    } = $props();

    const t = useTranslator();
    const id = $props.id();
    let search = $state('');
    const byName = $derived(new Map(columns.map((column) => [column.name, column])));
    const names = $derived(columns.map((column) => column.name));
    const kept = $derived(
        title !== undefined && names.includes(title) && !layout.pinned.includes(title) ? title : undefined,
    );
    const ordered = $derived(withKept(orderedColumns(layout, names), kept));
    const movable = $derived(names.filter((name) => name !== kept));
    const wanted = $derived(foldSearch(search.trim()));
    const found = $derived(ordered.filter((name) => foldSearch(byName.get(name)!.label).includes(wanted)));
    // A drag among the columns that a search found says nothing of the others.
    const sorts = $derived(wanted === '' && movable.length > 1);

    function withKept(order: string[], name: string | undefined) {
        if (name === undefined) return order;
        const rest = order.filter((other) => other !== name);
        const at = rest.filter((other) => layout.pinned.includes(other)).length;
        return [...rest.slice(0, at), name, ...rest.slice(at)];
    }
    type Row = Column & { isKept: boolean; isPinned: boolean };
    const rowsOf = (order: string[]): Row[] =>
        withKept(order, found.includes(kept ?? '') ? kept : undefined).map((name) => {
            const isKept = name === kept;
            return { ...byName.get(name)!, isKept, isPinned: isKept || layout.pinned.includes(name) };
        });
    // A pinned column moves among the pinned ones, and any other among the rest.
    const groupOf = (name: string) =>
        ordered.filter((other) => other !== kept && layout.pinned.includes(other) === layout.pinned.includes(name));

    // The column moves among the others, which takes the focus off its button.
    async function pin({ name, isPinned }: { name: string; isPinned: boolean }, event: MouseEvent) {
        const button = event.currentTarget as HTMLElement;
        onLayout(withPinned(layout, name, !isPinned, measure(name)));
        await tick();
        if (document.activeElement === document.body) button.focus();
    }
</script>

<section class="flex flex-col gap-2" aria-labelledby={`${id}-heading`}>
    <div class="flex min-h-7 items-center justify-between gap-2">
        <h3 class="text-sm font-medium" id={`${id}-heading`}>{t('table.columns')}</h3>
        {#if !sameLayout(layout, defaultLayout, columns)}
            <Button class="-me-2.75" variant="ghost" size="sm" onclick={() => onLayout(defaultLayout)}>
                {t('table.layout.reset')}
            </Button>
        {/if}
    </div>
    {#if columns.length >= SEARCHED_FROM}
        <InputGroup>
            <InputGroupInput
                bind:value={search}
                aria-label={t('table.layout.search')}
                placeholder={t('table.layout.search')}
            />
            <InputGroupAddon><SearchIcon aria-hidden="true" /></InputGroupAddon>
        </InputGroup>
    {/if}
    <SortableInstructions id={`${id}-instructions`} />
    {#if found.length === 0}
        <p class="py-2 text-sm text-muted-foreground" role="status">{t('table.layout.no_columns')}</p>
    {/if}
    <SortableList
        class="-mx-1 flex flex-col"
        keys={found.filter((name) => name !== kept)}
        onReorder={(order) => onLayout(withOrder(layout, order))}
    >
        {#snippet render({ props, state, children })}
            <ul {...props} aria-labelledby={`${id}-heading`}>
                {@render children?.(state)}
            </ul>
        {/snippet}
        {#snippet children(order)}
            {#each rowsOf(order) as column (column.name)}
                {#if column.isKept}
                    <li class={PLACE} data-column={column.name}>{@render controls(column)}</li>
                {:else}
                    <SortableItem
                        class={cn(PLACE, 'data-dragging:bg-popover')}
                        value={column.name}
                        data-column={column.name}
                    >
                        {#snippet render({ props })}<li {...props}>{@render controls(column)}</li>{/snippet}
                    </SortableItem>
                {/if}
            {/each}
        {/snippet}
    </SortableList>
</section>

{#snippet controls(column: Row)}
    {#if sorts}
        {#if column.isKept}
            <span class="size-6 shrink-0"></span>
        {:else}
            <SortableHandle
                class="relative hit-area text-muted-foreground"
                value={column.name}
                label={column.label}
                instructions={`${id}-instructions`}
                size="xs"
            />
        {/if}
    {/if}
    <Checkbox
        id={`${id}-${column.name}`}
        bind:checked={
            () => layout.columnVisibility[column.name] !== false,
            (checked) => onLayout(withVisibility(layout, column.name, checked === true))
        }
        disabled={!column.toggleable}
    />
    <Label class="min-w-0 flex-1 self-stretch py-1.5 leading-5 font-normal" for={`${id}-${column.name}`}>
        <span class="truncate">{column.label}</span>
    </Label>
    <!-- A disabled one keeps the focus, so that its tooltip shows. -->
    <Tooltip type="label">
        <TooltipTrigger>
            {#snippet render({ props, state, children })}
                <Button
                    {...props}
                    aria-label={t('table.layout.pin', { label: column.label })}
                    variant={column.isPinned ? 'secondary' : 'ghost'}
                    size="icon-xs"
                    aria-pressed={column.isPinned}
                    disabled={column.isKept}
                    focusableWhenDisabled
                    onclick={(event: MouseEvent) => pin(column, event)}
                >
                    {@render children?.(state)}
                </Button>
            {/snippet}
            <PinIcon aria-hidden="true" />
        </TooltipTrigger><TooltipContent>
            {t('table.layout.pin', { label: column.label })}
        </TooltipContent>
    </Tooltip>
    <ColumnOptions
        label={column.label}
        width={layout.columnSizing[column.name]}
        group={groupOf(column.name)}
        name={column.name}
        onWidth={(width) => onLayout(withWidth(layout, column.name, width))}
        onMove={(offset) => onLayout(withMoved(layout, movable, column.name, offset))}
    />
{/snippet}
