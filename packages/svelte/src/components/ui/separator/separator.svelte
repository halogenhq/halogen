<script lang="ts">
    import { Separator as SeparatorPrimitive } from '@ui-sdk/svelte/separator';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        orientation = 'horizontal',
        ...props
    }: ComponentProps<typeof SeparatorPrimitive> = $props();
</script>

<SeparatorPrimitive
    {orientation}
    class={cn(
        'shrink-0 bg-border data-horizontal:h-px data-horizontal:w-full data-vertical:w-px data-vertical:self-stretch',
        className,
    )}
    {...props}
/>
