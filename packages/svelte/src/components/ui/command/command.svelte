<script lang="ts">
    import { Command as CommandPrimitive } from '@ui-sdk/svelte/command';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        value = $bindable(),
        query = $bindable(),
        ...props
    }: ComponentProps<typeof CommandPrimitive> = $props();
</script>

<CommandPrimitive
    class={cn('flex size-full flex-col overflow-hidden rounded-xl! bg-popover p-1 text-popover-foreground', className)}
    bind:value
    bind:query
    {...props}
/>
