<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { HeadingLevel } from '@/components/table/list-frame';
    import { cn } from '@/lib/cn';
    import GroupTitle from './group-title.svelte';

    let {
        title,
        collapsible,
        collapsed,
        level,
        isBand,
        onToggle,
        summary,
    }: {
        title: string;
        collapsible: boolean;
        collapsed: boolean;
        level: HeadingLevel;
        // From edge to edge of the list's card, between ruled records.
        isBand?: boolean;
        onToggle: () => void;
        // At the heading's end, for a group that is collapsed or sums up a single column.
        summary?: Snippet;
    } = $props();
</script>

<div
    class={cn(
        'flex flex-wrap items-center gap-x-3 gap-y-0.5 bg-muted py-1 text-sm',
        isBand ? 'min-h-10 border-b px-4' : 'min-h-8 rounded-md px-3',
    )}
    data-group-row=""
>
    <svelte:element this={level} class="min-w-0">
        <GroupTitle {title} {collapsible} {collapsed} onToggle={() => onToggle()} />
    </svelte:element>
    {@render summary?.()}
</div>
