<script lang="ts">
    import { colorClass } from '@halogenhq/core';
    import { Button, type ButtonProps } from '@/components/patterns/button';
    import { cn } from '@/lib/cn';

    // An alert dialog's answer as the panel's button. One that destroys is filled, as a danger action's is, since it's
    // the dialog's one answer.
    let { variant, class: className, ...props }: ButtonProps = $props();
    const destroys = $derived(variant === 'destructive');
</script>

<Button
    data-slot="alert-dialog-action"
    variant={destroys ? undefined : variant}
    class={cn(
        'h-auto min-h-8 min-w-0 shrink py-1 whitespace-normal',
        destroys && colorClass('danger', 'solid'),
        className,
    )}
    {...props}
/>
