<script lang="ts">
    import type { Snippet } from 'svelte';
    import { SortableButtons, SortableHandle, SortableItem } from '@/components/fields/sortable';
    import ChipRemove from '@/components/patterns/chip-remove.svelte';
    import { ComboboxChip } from '@/components/ui/combobox';
    import { cn } from '@/lib/cn';

    let {
        value,
        name,
        removeLabel,
        buttons = false,
        instructions,
        class: className,
        children,
    }: {
        value: string;
        name: string;
        removeLabel?: string;
        buttons?: boolean;
        // Those of the list's handles, in a list that reorders.
        instructions?: string;
        class?: string;
        children: Snippet;
    } = $props();
</script>

{#snippet sortable({ props, children, state }: { props: object; children?: Snippet<[any]>; state: unknown })}
    <SortableItem {...props} {value}>{@render children?.(state)}</SortableItem>
{/snippet}

<ComboboxChip
    {value}
    showRemove={false}
    class={cn('max-w-full min-w-0', className, instructions && 'ps-0')}
    render={instructions ? sortable : undefined}
>
    {#if instructions}<SortableHandle {value} label={name} {instructions} size="xs" />{/if}
    <span class="min-w-0 truncate"><bdi>{@render children()}</bdi></span>
    {#if instructions && buttons}<SortableButtons {value} label={name} inline />{/if}
    {#if removeLabel}<ChipRemove label={removeLabel} />{/if}
</ComboboxChip>
