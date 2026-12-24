<script lang="ts">
    import { NavigationMenuViewport as NavigationMenuViewportPrimitive } from '@ui-sdk/svelte/navigation-menu';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        side = 'bottom',
        sideOffset = 8,
        align = 'start',
        alignOffset = 0,
        ...props
    }: ComponentProps<typeof NavigationMenuViewportPrimitive> = $props();
</script>

<NavigationMenuViewportPrimitive
    {side}
    {sideOffset}
    {align}
    {alignOffset}
    class={cn(
        'relative h-(--viewport-height) w-(--viewport-width) max-w-(--available-width) origin-(--transform-origin) overflow-hidden rounded-lg bg-popover text-popover-foreground shadow ring-1 ring-foreground/10 transition-[opacity,transform,width,height,scale,translate] duration-[0.35s] ease-[cubic-bezier(0.22,1,0.36,1)] outline-none data-ending-style:scale-90 data-ending-style:opacity-0 data-ending-style:duration-150 data-starting-style:scale-90 data-starting-style:opacity-0',
        className,
    )}
    {...props}
/>
