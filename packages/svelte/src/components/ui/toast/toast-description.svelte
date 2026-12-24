<script lang="ts">
    import { ToastDescription as ToastDescriptionPrimitive } from '@ui-sdk/svelte/toast';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof ToastDescriptionPrimitive> = $props();
</script>

<ToastDescriptionPrimitive class={cn('text-sm text-muted-foreground', className)} {...props} />
