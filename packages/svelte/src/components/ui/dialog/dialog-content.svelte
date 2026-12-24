<script lang="ts">
    import XIcon from '@lucide/svelte/icons/x';
    import { DialogClose, DialogContent as DialogContentPrimitive } from '@ui-sdk/svelte/dialog';
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/ui/button';
    import { cn } from '@/lib/cn';
    import DialogOverlay from './dialog-overlay.svelte';

    let {
        class: className,
        children: content,
        showCloseButton = true,
        ...props
    }: ComponentProps<typeof DialogContentPrimitive> & {
        showCloseButton?: boolean;
    } = $props();
</script>

<DialogOverlay />
<DialogContentPrimitive
    class={cn(
        'fixed top-1/2 start-1/2 grid w-full max-w-[calc(100%-2rem)] -translate-x-1/2 rtl:translate-x-1/2 -translate-y-1/2 gap-4 rounded-xl bg-popover p-4 text-sm text-popover-foreground ring-1 ring-foreground/10 duration-100 outline-none sm:max-w-sm data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:fill-mode-forwards data-closed:zoom-out-95',
        className,
    )}
    {...props}
>
    {#snippet children(state)}
        {@render content?.(state)}
        {#if showCloseButton}
            <DialogClose>
                {#snippet render({ props })}
                    <Button variant="ghost" size="icon-sm" {...props} class="absolute top-2 end-2">
                        <XIcon />
                        <span class="sr-only">Close</span>
                    </Button>
                {/snippet}
            </DialogClose>
        {/if}
    {/snippet}
</DialogContentPrimitive>
