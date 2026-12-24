<script lang="ts">
    import { MenuSubContent as MenuSubContentPrimitive } from '@ui-sdk/svelte/menu';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        align = 'start',
        alignOffset = -3,
        side = 'end',
        sideOffset = 0,
        class: className,
        ...props
    }: ComponentProps<typeof MenuSubContentPrimitive> = $props();
</script>

<MenuSubContentPrimitive
    {align}
    {alignOffset}
    {side}
    {sideOffset}
    class={cn(
        'max-h-(--available-height) w-auto min-w-[96px] origin-(--transform-origin) overflow-x-hidden overflow-y-auto rounded-lg bg-popover p-1 text-popover-foreground shadow-lg ring-1 ring-foreground/10 duration-100 outline-none data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:overflow-hidden data-closed:fade-out-0 data-closed:zoom-out-95',
        className,
    )}
    {...props}
/>
