<script module lang="ts">
    // A table narrows a text that wraps to its longest word before it scrolls, so the text keeps a readable measure.
    const WRAPPED = 'whitespace-normal group-data-fluid/cell:min-w-64';
</script>

<script lang="ts">
    import type { TextColumn } from '@halogenhq/core';
    import { type TextFormat, FONT_WEIGHTS } from '@halogenhq/core/value-look';
    import { cn } from '@/lib/cn';
    import CutText from './cut-text.svelte';
    import { CELL_ITEMS, FONT_FAMILIES, LINE_CLAMP, lines, TEXT_SIZES } from './text';
    import TextItem from './text-item.svelte';

    // The value as its column lays it out: as HTML, as bullet points, or as a line or a list of its items.
    let {
        column,
        state: value,
        format,
        items,
        more,
        truncate,
        withTooltip,
    }: {
        column: TextColumn;
        state: unknown;
        format: (item: unknown) => TextFormat;
        items: unknown[];
        // What stands for the items that the list leaves out.
        more?: string;
        truncate: boolean;
        withTooltip: boolean;
    } = $props();

    const clamp = $derived(column.lineClamp ? lines(column.lineClamp) : undefined);
    const type = $derived(
        cn(
            column.size && TEXT_SIZES[column.size],
            column.weight && FONT_WEIGHTS[column.weight],
            column.fontFamily && FONT_FAMILIES[column.fontFamily],
        ),
    );
    // Wrapped text flows as lines, which `lineClamp` counts, rather than as a row of boxes, and so does cut text, whose
    // last line the ellipsis ends.
    const layout = $derived.by(() => {
        if (column.list) return cn('flex flex-col gap-1', CELL_ITEMS);
        if (column.wrap) return cn('block break-words', WRAPPED);
        return truncate ? 'block truncate' : 'inline-flex flex-wrap items-center gap-1';
    });
    const isCut = $derived(truncate && !withTooltip && !column.list && !column.wrap);
</script>

{#snippet line()}
    {#each items as item, index (index)}
        <TextItem format={format(item)} {item} last={!!column.list || index === items.length - 1} />
    {/each}{#if more}
        <!-- The space stands where the boxes flow as text, as in a card's title. -->{' '}<span
            class="text-muted-foreground"
        >
            {more}
        </span>
    {/if}
{/snippet}

{#if column.html}
    <!-- The server rendered the Markdown, or took the HTML, and sanitized it with the rich editor's allow-list. -->
    <!-- eslint-disable svelte/no-at-html-tags -->
    <div class={cn('rich-content', WRAPPED, type, clamp && LINE_CLAMP)} style={clamp}>{@html String(value)}</div>
    <!-- eslint-enable svelte/no-at-html-tags -->
{:else if column.bulleted}
    <ul class={cn('flex list-disc flex-col gap-1 ps-5 marker:text-muted-foreground', type)}>
        {#each items as item, index (index)}
            <li><TextItem format={format(item)} {item} last /></li>
        {/each}
        {#if more}
            <li class="list-none"><span class="text-muted-foreground">{more}</span></li>
        {/if}
    </ul>
{:else if isCut}
    <CutText of={[items, more, type]} class={type}>{@render line()}</CutText>
{:else}
    <span
        data-cell-list={column.list ? '' : undefined}
        class={cn(layout, type, column.wrap && clamp && LINE_CLAMP)}
        style={column.wrap ? clamp : undefined}
    >
        {@render line()}
    </span>
{/if}
