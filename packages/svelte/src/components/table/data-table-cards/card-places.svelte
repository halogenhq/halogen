<script lang="ts">
    import type { Column } from '@halogenhq/core';
    import {
        WITHOUT_TEXT,
        cardPlaces,
        cellDescription,
        hasSwatch,
        isDateColumn,
        showsMark,
    } from '@halogenhq/core/table';
    import { ActionsCell, useRows, type RowState } from '@/components/table/data-table-cells';
    import { cn } from '@/lib/cn';
    import CardCell from './card-cell.svelte';
    import DescriptionCell from './description-cell.svelte';

    // Its margins are the gaps, whose last one the list's own margin takes back. In the narrowest list, a value too
    // wide for its label's line goes under the label.
    const FACT = 'me-3 my-0.5 inline-flex max-w-[calc(100%-var(--spacing)*3)] min-w-0 gap-x-1 @max-xs/list:flex-wrap';

    // Beside the action's float, a box takes the room that is left and cuts itself, where a line of text would drop below.
    const BESIDE_ACTION = 'me-0 flex max-w-full pe-3 @max-xs/list:flex-nowrap';

    let {
        columns,
        linkColumn,
        state: row,
        isBrief,
    }: { columns: Column[]; linkColumn: string | undefined; state: RowState; isBrief?: boolean } = $props();
    const rows = useRows();
    const record = $derived(row.record);
    const places = $derived(cardPlaces(columns, linkColumn, rows.linkColumns, record));
    const under = $derived(places.title && cellDescription(places.title, record));
    // A swatch is a mark for the eye to run down a list, so its column leads the line under the title. Without such a line it
    // stays with the facts.
    const lead = $derived(
        under || places.description ? places.meta.find((column) => hasSwatch(column, record)) : undefined,
    );
    const facts = $derived(places.meta.filter((column) => column !== lead));
</script>

{#if isBrief && places.title && places.badge}
    <div class="flex min-w-0 items-center gap-3">
        <div class="min-w-0 flex-1 truncate font-medium" data-column={places.title.name}>
            <CardCell column={places.title} {record} withoutDescription truncate />
        </div>
        <div class="flex shrink-0" data-column={places.badge.name}>
            <span class="sr-only">{`${places.badge.label}: `}</span>
            <CardCell column={places.badge} {record} />
        </div>
    </div>
{:else}
    <!-- A word longer than the card breaks at its edge: the cell's inline boxes keep to the title's width rather than
             to their longest word. They are inline here, so that only the first line makes room for the actions, but for a
             list, for images and colors, and for an icon's or an avatar's row. -->
    {#if places.title}
        <div
            class="text-base/5.5 font-semibold wrap-break-word [&_*]:max-w-full [&_*]:min-w-0 [&_span:has(>svg)]:flex [&_span:not(:has(>svg),[data-cell-list],[data-cell-values],:has(>[data-slot=avatar]),[data-slot=avatar],[data-slot=avatar]_*)]:inline"
            data-column={places.title.name}
        >
            <CardCell column={places.title} {record} withoutDescription />
        </div>
    {/if}
    <!-- The room around it keeps a lead's target clear of the title's and the facts' own. -->
    {#if under || places.description}
        <div
            class={cn(
                'mt-1 clear-end flex min-w-0 items-center gap-2 text-sm text-muted-foreground',
                lead && 'pointer-coarse:py-1.5',
            )}
        >
            <!-- Its control's target reaches past the line, which stays as high as its text, and its padding is the gap
                 after it. -->
            {#if lead}
                <div
                    class="-my-3 flex max-w-1/2 min-w-0 shrink-0 text-foreground has-[button]:-me-2"
                    data-column={lead.name}
                >
                    <span class="sr-only">{`${lead.label}: `}</span>
                    <CardCell column={lead} {record} truncate />
                </div>
            {/if}
            {#if under}
                <span class="truncate" data-column={places.title!.name} data-cell-description="">{under}</span>
            {:else if places.description}
                <DescriptionCell column={places.description} {record} />
            {/if}
        </div>
    {/if}
    {#if places.description && under}
        <div class="mt-1 flex min-w-0 text-muted-foreground">
            <DescriptionCell column={places.description} {record} />
        </div>
    {/if}
    <!-- The facts flow as text around the action's float, so that only their first line makes room for it. Right under
             the title, its target starts where the menu's ends. The gap keeps the tooltip of one line 24 px clear of a control on
             the next, and a link is 24 px high, as the row's controls can be right under it, on a line that stays as high as
             its text. A space between the two would keep `empty:` from matching, and one between the facts would part them. -->
    <div
        class={cn(
            'flow-root min-w-0 text-sm empty:hidden',
            (places.title || places.description) && 'mt-1 pt-1',
            rows.reserved.primary &&
                (under || places.description ? 'pointer-coarse:pt-2' : 'clear-end pointer-coarse:pt-5'),
        )}
    >
        <!-- As high as the line whose middle it stands on, however high its button is. -->
        {#if rows.reserved.primary}
            <div class="float-end -me-2.5 flex h-lh items-center empty:hidden pointer-coarse:mb-3">
                <ActionsCell place="primary" />
            </div>
        {/if}{#if places.badge || facts.length > 0}
            <dl class="-my-0.5 -me-3 [&_a]:-my-1 [&_a]:min-h-6">
                <!-- First, so that the badges of a list's cards line up. -->
                {#if places.badge}
                    <div class={FACT}>
                        <dt class="sr-only">{places.badge.label}</dt>
                        <dd class="flex min-w-0" data-column={places.badge.name}>
                            <CardCell column={places.badge} {record} />
                        </dd>
                    </div>
                {/if}{#each facts as column, index (column.name)}
                    <div
                        class={cn(
                            FACT,
                            !places.badge && index === 0 && rows.reserved.primary && BESIDE_ACTION,
                            WITHOUT_TEXT.has(column.component) ? 'items-center' : 'items-baseline',
                        )}
                    >
                        <!-- An avatar or a swatch marks what the value is, as the label would. -->
                        <dt class={cn('shrink-0 text-muted-foreground', showsMark(column, record) && 'sr-only')}>
                            {column.label}
                        </dt>
                        <!-- The value cuts its own text, so a tooltip's trigger in it keeps its hit area. -->
                        <dd class="flex min-w-0" data-column={column.name}>
                            <CardCell {column} {record} truncate={!isDateColumn(column)} />
                        </dd>
                    </div>
                {/each}
            </dl>
        {/if}
    </div>
{/if}
