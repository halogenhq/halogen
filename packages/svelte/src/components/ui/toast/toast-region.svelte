<script lang="ts">
    import { ToastRegion as ToastRegionPrimitive } from '@ui-sdk/svelte/toast';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ToastRegionPrimitive> = $props();
</script>

<ToastRegionPrimitive
    class={cn(
        'pointer-events-none fixed inset-x-4 top-auto bottom-4 z-50 m-0 mx-auto w-auto max-w-sm overflow-visible border-0 bg-transparent p-0 outline-none sm:end-4 sm:start-auto sm:mx-0 sm:w-full',
        className,
    )}
    {...props}
/>
