<script lang="ts">
    import { Tabs as TabsPrimitive } from '@ui-sdk/svelte/tabs';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        orientation = 'horizontal',
        value = $bindable(),
        ...props
    }: ComponentProps<typeof TabsPrimitive> = $props();
</script>

<TabsPrimitive
    {orientation}
    class={cn('group/tabs flex gap-2 data-horizontal:flex-col', className)}
    bind:value
    {...props}
/>
