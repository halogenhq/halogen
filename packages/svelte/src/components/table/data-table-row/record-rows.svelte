<script lang="ts">
    import type { Snippet } from 'svelte';
    import { TableBody } from '@/components/ui/table';
    import { useNavigation } from '@/lib/use-row-navigation.svelte';
    import { Root } from './parts';

    let {
        onRowToggle,
        class: className,
        children: rows,
    }: { onRowToggle: (key: string) => void; class?: string; children: Snippet } = $props();

    // Core's `rows` moves the keyboard along the rows. The shortcut sheet lists its keys while the table shows.
    useNavigation('rows');
</script>

<Root class={className} {onRowToggle}>
    {#snippet render({ props, state, children })}
        <TableBody {...props}>{@render children?.(state)}</TableBody>
    {/snippet}
    {@render rows()}
</Root>
