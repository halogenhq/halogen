<script lang="ts">
    import { AlertDialogDescription as AlertDialogDescriptionPrimitive } from '@ui-sdk/svelte/alert-dialog';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof AlertDialogDescriptionPrimitive> = $props();
</script>

<AlertDialogDescriptionPrimitive
    class={cn(
        'text-sm text-balance text-muted-foreground md:text-pretty *:[a]:underline *:[a]:underline-offset-3 *:[a]:hover:text-foreground',
        className,
    )}
    {...props}
/>
