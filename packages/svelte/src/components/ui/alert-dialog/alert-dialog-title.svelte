<script lang="ts">
    import { AlertDialogTitle as AlertDialogTitlePrimitive } from '@ui-sdk/svelte/alert-dialog';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof AlertDialogTitlePrimitive> = $props();
</script>

<AlertDialogTitlePrimitive
    class={cn(
        'text-base font-medium sm:group-data-[size=default]/alert-dialog-content:group-has-data-[slot=alert-dialog-media]/alert-dialog-content:col-start-2',
        className,
    )}
    {...props}
/>
