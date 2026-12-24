<script lang="ts">
    import { ToastTitle as ToastTitlePrimitive } from '@ui-sdk/svelte/toast';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ToastTitlePrimitive> = $props();
</script>

<ToastTitlePrimitive class={cn('text-sm font-medium', className)} {...props} />
