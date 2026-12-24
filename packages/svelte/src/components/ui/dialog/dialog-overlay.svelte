<script lang="ts">
    import { DialogBackdrop as DialogBackdropPrimitive } from '@ui-sdk/svelte/dialog';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof DialogBackdropPrimitive> = $props();
</script>

<DialogBackdropPrimitive
    class={cn(
        'fixed inset-0 bg-black/10 duration-100 supports-backdrop-filter:backdrop-blur-xs data-open:animate-in data-open:fade-in-0 data-closed:animate-out data-closed:fade-out-0 data-closed:fill-mode-forwards',
        className,
    )}
    {...props}
/>
