<script lang="ts">
    import { SelectContent as SelectContentPrimitive } from '@ui-sdk/svelte/select';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        side = 'bottom',
        sideOffset = 4,
        align = 'center',
        alignOffset = 0,
        alignItemWithTrigger = true,
        ...props
    }: ComponentProps<typeof SelectContentPrimitive> = $props();
</script>

<SelectContentPrimitive
    {side}
    {sideOffset}
    {align}
    {alignOffset}
    {alignItemWithTrigger}
    data-align-trigger={alignItemWithTrigger}
    class={cn(
        'relative max-h-[max(var(--available-height),12rem)] w-(--anchor-width) min-w-36 origin-(--transform-origin) overflow-x-hidden overflow-y-auto rounded-lg bg-popover text-popover-foreground shadow-md ring-1 ring-foreground/10 transition-none duration-100 data-[align-trigger=true]:animate-none data-[side=bottom]:slide-in-from-top-2 data-[side=left]:slide-in-from-right-2 data-[side=right]:slide-in-from-left-2 data-[side=top]:slide-in-from-bottom-2 data-open:animate-in data-open:fade-in-0 data-open:zoom-in-95 data-closed:animate-out data-closed:fade-out-0 data-closed:zoom-out-95',
        className,
    )}
    {...props}
/>
