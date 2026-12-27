<script lang="ts">
    import type { Snippet } from 'svelte';
    import { TableBody } from '@/components/ui/table';
    import { useNavigation } from '@/lib/use-row-navigation.svelte';
    import { Root } from './parts';

    let {
        onRowToggle,
        onBranchToggle,
        class: className,
        children: rows,
    }: {
        onRowToggle: (key: string) => void;
        onBranchToggle?: (key: string, open: boolean) => void;
        class?: string;
        children: Snippet;
    } = $props();

    // Core's `rows` moves the keyboard along the rows. The shortcut sheet lists its keys while the table shows.
    useNavigation('rows');
    useNavigation('branches', () => !!onBranchToggle);
</script>

<Root class={className} {onRowToggle} {onBranchToggle}>
    {#snippet render({ props, state, children })}
        <TableBody {...props}>{@render children?.(state)}</TableBody>
    {/snippet}
    {@render rows()}
</Root>
