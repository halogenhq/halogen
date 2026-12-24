<script lang="ts">
    import { DialogDescription as DialogDescriptionPrimitive } from '@ui-sdk/svelte/dialog';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof DialogDescriptionPrimitive> = $props();
</script>

<DialogDescriptionPrimitive
    class={cn(
        'text-sm text-muted-foreground *:[a]:underline *:[a]:underline-offset-3 *:[a]:hover:text-foreground',
        className,
    )}
    {...props}
/>
