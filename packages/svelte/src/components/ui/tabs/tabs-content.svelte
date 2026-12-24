<script lang="ts">
    import { TabsPanel as TabsPanelPrimitive } from '@ui-sdk/svelte/tabs';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof TabsPanelPrimitive> = $props();
</script>

<TabsPanelPrimitive class={cn('flex-1 text-sm outline-none', className)} {...props} />
