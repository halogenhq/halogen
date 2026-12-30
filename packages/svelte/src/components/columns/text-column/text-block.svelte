<script lang="ts">
    import { cellState, inCurrency, type ResourceRecord, type TextColumn } from '@halogenhq/core';
    import { fallbackLocale } from '@halogenhq/core/content-locales';
    import { formatDate } from '@halogenhq/core/formatted-date';
    import type { TextFormat } from '@halogenhq/core/value-look';
    import CellLink, { type CellLinkSnippet } from '@/components/columns/cell-link.svelte';
    import ValueTip from '@/components/columns/value-tip.svelte';
    import { Button } from '@/components/patterns/button';
    import FallbackLocale from '@/components/patterns/fallback-locale.svelte';
    import { Peek } from '@/components/peek';
    import { cn } from '@/lib/cn';
    import { useFormattingLocale, useTimeZone } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import { CELL_DESCRIPTION, CELL_ITEMS, useRecords } from './text';
    import TextContent from './text-content.svelte';

    // A text cell's value with its link, its tooltip and its card, over its description and its list's button.
    let {
        column,
        record,
        state: value,
        items,
        iconOf,
        truncate,
        description,
        link,
    }: {
        column: TextColumn;
        record: ResourceRecord;
        state: unknown;
        items: unknown[];
        // The icon in an item's badge.
        iconOf: (item: unknown) => TextColumn['icon'];
        truncate: boolean;
        description?: string;
        link?: CellLinkSnippet;
    } = $props();
    const t = useTranslator();
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    const records = useRecords();

    const own = $derived(cellState(record, column.name));

    let expanded = $state(false);
    const limited = $derived(column.limitList && !expanded ? items.slice(0, column.limitList) : items);
    const hidden = $derived(column.limitList ? items.length - column.limitList : 0);
    const more = $derived(
        hidden > 0 && !column.expandableLimitedList ? t('table.list.more', { count: hidden }) : undefined,
    );

    const dateTooltip = $derived.by(() => {
        if (!column.dateTooltip || typeof value !== 'string') return undefined;
        if (column.dateTooltip === 'since') records();
        return formatDate(value, {
            format: column.dateTooltip,
            locale: locale.current,
            timeZone: column.timezone ?? timeZone.current,
            dateStyle: column.dateStyle ?? undefined,
            timeStyle: column.timeStyle ?? undefined,
        })?.text;
    });
    const tooltip = $derived(own?.tooltip ?? column.tooltip ?? dateTooltip);

    const format = (item: unknown): TextFormat => ({
        ...inCurrency(column, own?.currency),
        ...(own?.color && { colors: [], color: own.color }),
        linked: !!link || !!tooltip,
        badgeIcon: iconOf(item),
    });
    const fallback = $derived(fallbackLocale(record, column.name));
</script>

{#snippet content()}
    <TextContent {column} state={value} {format} items={limited} {more} {truncate} withTooltip={!!tooltip} />
{/snippet}

<span class={cn('inline-flex flex-col', CELL_ITEMS, truncate && 'min-w-0 *:max-w-full')}>
    <Peek
        url={own?.peek}
        label={column.label}
        beside={!!link || !!tooltip || !!column.html || !!column.phone}
        class={truncate ? 'block max-w-full' : undefined}
    >
        <CellLink {link}>
            <!-- Its line is shorter than a target, which core's hit area makes up: 24 px with a mouse, 44 px on a coarse
            pointer. -->
            <ValueTip
                text={tooltip}
                inLink={!!link}
                class={cn('relative hit-area cursor-default text-start', truncate && 'block max-w-full')}
            >
                {#if fallback}
                    <span class="inline-flex max-w-full items-center gap-1.5">
                        {@render content()}<FallbackLocale locale={fallback} />
                    </span>
                {:else}
                    {@render content()}
                {/if}
            </ValueTip>
        </CellLink>
    </Peek>{#if description}
        <span
            data-cell-description=""
            class={cn(
                'text-[0.8125rem]/4.5 font-normal text-muted-foreground',
                truncate ? 'truncate' : CELL_DESCRIPTION,
            )}
        >
            <bdi>{description}</bdi>
        </span>
    {/if}{#if hidden > 0 && column.expandableLimitedList}
        <!-- Without the button's own padding and border, its words start where the list's do. -->
        <Button
            variant="link"
            size="xs"
            class="-mx-px px-0"
            aria-expanded={expanded}
            onclick={() => (expanded = !expanded)}
        >
            {expanded ? t('table.list.show_less') : t('table.list.show_more', { count: hidden })}
        </Button>
    {/if}
</span>
