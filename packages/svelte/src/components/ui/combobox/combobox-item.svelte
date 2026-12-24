<script lang="ts">
    import CheckIcon from '@lucide/svelte/icons/check';
    import {
        ComboboxItem as ComboboxItemPrimitive,
        ComboboxItemIndicator as ComboboxItemIndicatorPrimitive,
    } from '@ui-sdk/svelte/combobox';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, children: content, ...props }: ComponentProps<typeof ComboboxItemPrimitive> = $props();
</script>

<ComboboxItemPrimitive
    class={cn(
        "relative flex w-full cursor-default items-center gap-2 rounded-md py-1 pe-8 ps-1.5 text-sm outline-hidden select-none data-highlighted:bg-accent data-highlighted:text-accent-foreground not-data-[variant=destructive]:data-highlighted:**:text-accent-foreground data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
        className,
    )}
    {...props}
>
    {#snippet children(state)}
        {@render content?.(state)}
        <ComboboxItemIndicatorPrimitive
            class="pointer-events-none absolute end-2 flex size-4 items-center justify-center"
        >
            <CheckIcon class="pointer-events-none" />
        </ComboboxItemIndicatorPrimitive>
    {/snippet}
</ComboboxItemPrimitive>
