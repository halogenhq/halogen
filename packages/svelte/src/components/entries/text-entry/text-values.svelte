<script module lang="ts">
    const INSTANT = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/;
</script>

<script lang="ts">
    import type { Icon, TextEntry } from '@halogenhq/core';
    import { type TextFormat, FONT_WEIGHTS } from '@halogenhq/core/value-look';
    import { FONT_FAMILIES, LINE_CLAMP, lines, TEXT_SIZES, TextItem } from '@/components/columns/text-column';
    import { cn } from '@/lib/cn';

    // The value as its entry lays it out: as HTML, as bullet points, or as a line or a list of its items.
    let {
        component,
        items,
        more,
        linked,
        iconOf,
    }: {
        component: TextEntry;
        items: unknown[];
        // What stands for the items that the list leaves out.
        more?: string;
        linked: boolean;
        iconOf: (item: unknown) => Icon | undefined;
    } = $props();

    const format = (item: unknown): TextFormat => ({
        ...component,
        linked,
        badgeIcon: iconOf(item),
        format: component.format ?? (typeof item === 'string' && INSTANT.test(item) ? 'dateTime' : undefined),
    });
    const type = $derived(
        cn(
            TEXT_SIZES[component.size ?? 'sm'],
            // On the baseline of the values beside it.
            component.size === 'xs' && 'leading-5',
            component.weight && FONT_WEIGHTS[component.weight],
            component.fontFamily && FONT_FAMILIES[component.fontFamily],
        ),
    );
    const unwrapped = $derived(component.wrap === false);
    const clamp = $derived(component.lineClamp ? lines(component.lineClamp) : undefined);
    const clamped = $derived(!component.list && !component.badge && !unwrapped ? clamp : undefined);
</script>

{#if component.html}
    <!-- The server rendered the Markdown, or took the HTML, and sanitized it with the rich editor's allow-list. -->
    <!-- eslint-disable svelte/no-at-html-tags -->
    <div class={cn('rich-content min-w-0', type, clamp && LINE_CLAMP)} style={clamp}>{@html String(items[0])}</div>
    <!-- eslint-enable svelte/no-at-html-tags -->
{:else if component.bulleted}
    <ul class={cn('flex list-disc flex-col gap-1 ps-5 marker:text-muted-foreground', type)}>
        {#each items as item, index (index)}
            <li><TextItem format={format(item)} {item} last /></li>
        {/each}
        {#if more}
            <li class="list-none"><span class="text-muted-foreground">{more}</span></li>
        {/if}
    </ul>
{:else}
    <p
        class={cn(
            'min-w-0',
            unwrapped ? 'truncate' : 'break-words whitespace-pre-line',
            component.list ? 'flex flex-col items-start gap-1' : component.badge && 'flex flex-wrap gap-1',
            type,
            clamped && LINE_CLAMP,
        )}
        style={clamped}
    >
        {#each items as item, index (index)}
            <TextItem format={format(item)} {item} last={!!component.list || index === items.length - 1} />
        {/each}{#if more}{' '}<span class="text-muted-foreground">{more}</span>{/if}
    </p>
{/if}
