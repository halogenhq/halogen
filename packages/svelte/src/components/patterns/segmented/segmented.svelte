<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { ToggleGroup } from '@/components/ui/toggle-group';
    import type { ToggleVariants } from '@/components/ui/toggle';

    // One of a set, as joined buttons: what a list shows, not a value that a form holds, whose edge is a field's.
    let {
        value = $bindable(),
        onValueChange,
        children,
        ...props
    }: Omit<SvelteHTMLElements['div'], 'children'> & {
        size?: ToggleVariants['size'];
        value: string;
        onValueChange?: (value: string) => void;
        children?: Snippet;
    } = $props();

    function pick([next]: string[]) {
        if (next === undefined || next === value) return;
        value = next;
        onValueChange?.(next);
    }
</script>

<ToggleGroup
    {...props}
    {children}
    variant="outline"
    spacing={0}
    deselectable={false}
    bind:value={() => [value], pick}
/>
