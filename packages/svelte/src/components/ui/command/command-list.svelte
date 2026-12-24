<script lang="ts">
    import { CommandList as CommandListPrimitive } from '@ui-sdk/svelte/command';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof CommandListPrimitive> = $props();
</script>

<CommandListPrimitive
    class={cn('no-scrollbar max-h-72 scroll-py-1 overflow-x-hidden overflow-y-auto outline-none', className)}
    {...props}
/>
