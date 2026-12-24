<script lang="ts">
    import XIcon from '@lucide/svelte/icons/x';
    import { DialogClose, DialogContent as DialogContentPrimitive } from '@ui-sdk/svelte/dialog';
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/ui/button';
    import { cn } from '@/lib/cn';
    import SheetOverlay from './sheet-overlay.svelte';

    let {
        class: className,
        children: content,
        side = 'right',
        showCloseButton = true,
        ...props
    }: ComponentProps<typeof DialogContentPrimitive> & {
        side?: 'top' | 'right' | 'bottom' | 'left';
        showCloseButton?: boolean;
    } = $props();
</script>

<SheetOverlay />
<DialogContentPrimitive
    data-side={side}
    class={cn(
        'fixed z-50 flex flex-col gap-4 bg-popover bg-clip-padding text-sm text-popover-foreground shadow-lg transition duration-200 ease-in-out data-ending-style:opacity-0 data-starting-style:opacity-0 data-[side=bottom]:inset-x-0 data-[side=bottom]:bottom-0 data-[side=bottom]:h-auto data-[side=bottom]:border-t data-[side=bottom]:data-ending-style:translate-y-[2.5rem] data-[side=bottom]:data-starting-style:translate-y-[2.5rem] data-[side=left]:inset-y-0 data-[side=left]:left-0 data-[side=left]:h-full data-[side=left]:w-3/4 data-[side=left]:border-e data-[side=left]:data-ending-style:translate-x-[-2.5rem] rtl:data-[side=left]:data-ending-style:-translate-x-[-2.5rem] data-[side=left]:data-starting-style:translate-x-[-2.5rem] rtl:data-[side=left]:data-starting-style:-translate-x-[-2.5rem] data-[side=right]:inset-y-0 data-[side=right]:right-0 data-[side=right]:h-full data-[side=right]:w-3/4 data-[side=right]:border-s data-[side=right]:data-ending-style:translate-x-[2.5rem] rtl:data-[side=right]:data-ending-style:-translate-x-[2.5rem] data-[side=right]:data-starting-style:translate-x-[2.5rem] rtl:data-[side=right]:data-starting-style:-translate-x-[2.5rem] data-[side=top]:inset-x-0 data-[side=top]:top-0 data-[side=top]:h-auto data-[side=top]:border-b data-[side=top]:data-ending-style:translate-y-[-2.5rem] data-[side=top]:data-starting-style:translate-y-[-2.5rem] data-[side=left]:sm:max-w-sm data-[side=right]:sm:max-w-sm',
        className,
    )}
    {...props}
>
    {#snippet children(state)}
        {@render content?.(state)}
        {#if showCloseButton}
            <DialogClose>
                {#snippet render({ props })}
                    <Button variant="ghost" size="icon-sm" {...props} class="absolute top-3 end-3">
                        <XIcon />
                        <span class="sr-only">Close</span>
                    </Button>
                {/snippet}
            </DialogClose>
        {/if}
    {/snippet}
</DialogContentPrimitive>
