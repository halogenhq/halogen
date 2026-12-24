<script lang="ts">
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import { MenuSubTrigger as MenuSubTriggerPrimitive } from '@ui-sdk/svelte/menu';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        inset,
        children: content,
        ...props
    }: ComponentProps<typeof MenuSubTriggerPrimitive> & {
        inset?: boolean;
    } = $props();
</script>

<MenuSubTriggerPrimitive
    data-inset={inset}
    class={cn(
        "flex cursor-default items-center gap-1.5 rounded-md px-1.5 py-1 text-sm outline-hidden select-none focus:bg-accent focus:text-accent-foreground not-data-[variant=destructive]:focus:**:text-accent-foreground data-inset:ps-7 data-open:bg-accent data-open:text-accent-foreground [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
        className,
    )}
    {...props}
>
    {#snippet children(state)}
        {@render content?.(state)}
        <ChevronRightIcon class="rtl:rotate-180 ms-auto" />
    {/snippet}
</MenuSubTriggerPrimitive>
