<script lang="ts">
    import {
        Slider as SliderRoot,
        SliderControl,
        SliderIndicator,
        SliderThumb,
        SliderTrack,
    } from '@ui-sdk/svelte/slider';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        defaultValue,
        value = $bindable(),
        min = 0,
        max = 100,
        ...props
    }: ComponentProps<typeof SliderRoot> = $props();

    const values = $derived([value, defaultValue].find((candidate) => Array.isArray(candidate)) ?? [min, max]);
</script>

<SliderRoot
    class={cn('data-horizontal:w-full data-vertical:h-full', className)}
    {defaultValue}
    bind:value
    {min}
    {max}
    thumbAlignment="edge"
    {...props}
>
    <SliderControl
        class="relative flex w-full touch-none items-center select-none data-disabled:opacity-50 data-vertical:h-full data-vertical:min-h-40 data-vertical:w-auto data-vertical:flex-col"
    >
        <SliderTrack
            class="relative grow overflow-hidden rounded-full bg-muted select-none data-horizontal:h-1 data-horizontal:w-full data-vertical:h-full data-vertical:w-1"
        >
            <SliderIndicator class="bg-primary select-none data-horizontal:h-full data-vertical:w-full" />
        </SliderTrack>
        {#each values as _, index (index)}
            <SliderThumb
                {index}
                class="relative block size-3 shrink-0 rounded-full border border-ring bg-white ring-ring/50 transition-[color,box-shadow] select-none after:absolute after:-inset-2 hover:ring-3 focus-visible:ring-3 focus-visible:outline-hidden active:ring-3 disabled:pointer-events-none disabled:opacity-50"
            />
        {/each}
    </SliderControl>
</SliderRoot>
