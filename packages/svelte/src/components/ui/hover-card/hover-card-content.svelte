<script lang="ts">
    import { HoverCardContent as HoverCardContentPrimitive } from '@ui-sdk/svelte/hover-card';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        side = 'bottom',
        sideOffset = 4,
        align = 'center',
        alignOffset = 4,
        ...props
    }: ComponentProps<typeof HoverCardContentPrimitive> = $props();
</script>

<HoverCardContentPrimitive
    {align}
    {alignOffset}
    {side}
    {sideOffset}
    class={cn(
        'w-64 origin-(--transform-origin) rounded-lg bg-popover p-2.5 text-sm text-popover-foreground shadow-md ring-1 ring-foreground/10 outline-hidden duration-100 data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:zoom-out-95',
        className,
    )}
    {...props}
/>
