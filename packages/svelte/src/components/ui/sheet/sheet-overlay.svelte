<script lang="ts">
    import { DialogBackdrop as DialogBackdropPrimitive } from '@ui-sdk/svelte/dialog';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof DialogBackdropPrimitive> = $props();
</script>

<DialogBackdropPrimitive
    class={cn(
        'fixed inset-0 z-50 bg-black/10 transition-opacity duration-150 data-ending-style:opacity-0 data-starting-style:opacity-0 supports-backdrop-filter:backdrop-blur-xs',
        className,
    )}
    {...props}
/>
