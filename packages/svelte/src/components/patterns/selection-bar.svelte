<script lang="ts" generics="Item extends ToolbarItem">
    import XIcon from '@lucide/svelte/icons/x';
    import { announce } from '@ui-sdk/core';
    import { onMount, type Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { Toolbar, type ToolbarItem } from '@/components/patterns/toolbar';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    let {
        count,
        label,
        selectAll,
        onSelectAll,
        actions = [],
        control,
        menuItem,
        onClear,
        class: className,
    }: {
        // Worded, such as "3 selected".
        count: string;
        label: string;
        // The label of the offer to select every match, without which there is none.
        selectAll?: string;
        onSelectAll?: () => void;
        // The toolbar's items, which its snippets draw.
        actions?: Item[];
        control?: Snippet<[Item]>;
        menuItem?: Snippet<[Item]>;
        onClear: () => void;
        class?: string;
    } = $props();
    const t = useTranslator();
    // A status that comes with its text says nothing. Its later changes speak for themselves.
    onMount(() => announce(count));
</script>

<div role="region" aria-label={label} class={cn('flex min-w-0 items-center gap-2 text-sm', className)}>
    <span role="status" class="min-w-0 truncate font-medium tabular-nums">{count}</span>
    {#if selectAll}
        <Button variant="link" size="sm" class="flex-none px-1" onclick={() => onSelectAll?.()}>{selectAll}</Button>
    {/if}
    <Toolbar
        items={actions}
        {control}
        {menuItem}
        label={t('table.actions.open_bulk')}
        size="sm"
        class="min-w-7 flex-1 justify-end gap-1"
    />
    <Button
        variant="ghost"
        size="icon-sm"
        class="flex-none"
        aria-label={t('table.selection.clear')}
        onclick={() => onClear()}
    >
        <XIcon aria-hidden="true" />
    </Button>
</div>
