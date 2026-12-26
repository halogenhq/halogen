<script lang="ts">
    import { cellState, splitList, type ResourceRecord, type TextColumn } from '@halogenhq/core';
    import { awaitsLazyState, forValue, isBlank, valueText } from '@halogenhq/core/table';
    import CopyIcon from '@lucide/svelte/icons/copy';
    import CellLink, { type CellLinkSnippet } from '@/components/columns/cell-link.svelte';
    import { LazyPlaceholder, Placeholder } from '@/components/columns/placeholder';
    import Icon from '@/components/icon.svelte';
    import { Button } from '@/components/patterns/button';
    import { copyText } from '@/lib/clipboard';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import TextBlock from './text-block.svelte';

    let {
        column,
        value,
        record,
        truncate = false,
        description,
        link,
    }: {
        column: TextColumn;
        value: unknown;
        record: ResourceRecord;
        // Keeps the value and its description to one line each, as a table's title does.
        truncate?: boolean;
        description?: string;
        link?: CellLinkSnippet;
    } = $props();
    const t = useTranslator();

    const shown = $derived(isBlank(value) ? column.default : value);
    const items = $derived.by(() => {
        if (typeof shown === 'string' && column.separator) return splitList(shown, column.separator);
        return Array.isArray(shown) ? shown : [shown];
    });
    const iconOf = (item: unknown) => forValue(column.icons, item)?.icon;
    const one = $derived(items.length === 1);
    const icon = $derived(cellState(record, column.name)?.icon ?? (one ? iconOf(items[0]) : undefined) ?? column.icon);
    // A badge holds the icon of its value.
    const inBadge = $derived(!!column.badge && one);
</script>

{#snippet block()}
    <TextBlock
        {column}
        {record}
        state={shown}
        {items}
        iconOf={one ? () => icon : iconOf}
        {truncate}
        {description}
        {link}
    />
{/snippet}

{#if awaitsLazyState(column, record)}
    <LazyPlaceholder label={column.label} />
{:else if isBlank(shown)}
    <CellLink {link}><Placeholder text={column.placeholder} /></CellLink>
{:else}
    <!-- A card's title draws its parts inline, where a space between them would show. -->
    <span class={cn('inline-flex items-center gap-1.5', truncate && 'max-w-full')}>
        {#if icon && !inBadge}
            <!-- The text sets the value's baseline, which the icon before it would set at its bottom edge. -->
            <span class={cn('inline-flex items-baseline gap-1.5', truncate && 'min-w-0')}>
                <Icon name={icon} class="size-4 shrink-0 self-center text-muted-foreground" aria-hidden="true" />
                {@render block()}
            </span>
        {:else}
            {@render block()}
        {/if}{#if column.copyable}
            <Button
                variant="ghost"
                size="icon-xs"
                aria-label={t('table.copy', { label: column.label })}
                onclick={() => copyText(items.map(valueText).join(', '), t)}
            >
                <CopyIcon />
            </Button>
        {/if}
    </span>
{/if}
