<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { ToggleGroup } from '@/components/ui/toggle-group';
    import type { ToggleVariants } from '@/components/ui/toggle';
    import { cn } from '@/lib/cn';

    // A segment's tooltip renders after it, which would keep the registry's group from rounding the last one.
    const ROUND_END = '[&>button:last-of-type]:rounded-e-lg!';

    // One of a set, as joined buttons: what a list shows, not a value that a form holds, whose edge is a field's.
    let {
        value = $bindable(),
        onValueChange,
        children,
        class: className,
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
    class={cn(ROUND_END, className)}
    variant="outline"
    spacing={0}
    deselectable={false}
    bind:value={() => [value], pick}
/>
