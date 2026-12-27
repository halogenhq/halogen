<script lang="ts">
    import type { TreePlace } from '@halogenhq/core/table';
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    let {
        place,
        title,
        focusable,
        onToggle,
        children,
    }: {
        place: TreePlace;
        title: string;
        // The row takes the focus, and its arrow keys open and close the branch. A row that moves has only this button.
        focusable: boolean;
        onToggle: (open: boolean) => void;
        children: Snippet;
    } = $props();
    const t = useTranslator();
</script>

<div class="tree-cell" style:--tree-level={place.level - 1} data-tree-cell="">
    {#if place.isBranch}
        <Button
            type="button"
            variant="ghost"
            size="icon-xs"
            data-tree-toggle=""
            tabindex={focusable ? undefined : -1}
            aria-label={t(place.isOpen ? 'table.tree.hide' : 'table.tree.show', { title })}
            onclick={() => onToggle(!place.isOpen)}
        >
            <ChevronRightIcon
                class={cn('transition-transform duration-100', place.isOpen ? 'rotate-90' : 'rtl:rotate-180')}
                aria-hidden="true"
            />
        </Button>
    {:else}
        <span class="size-6 shrink-0" aria-hidden="true" data-tree-toggle=""></span>
    {/if}
    <div class="min-w-0 flex-1">
        {@render children()}
        {#if place.isParentHidden}
            <span class="block text-xs text-muted-foreground">{t('table.tree.hidden_parent')}</span>
        {/if}
    </div>
</div>
