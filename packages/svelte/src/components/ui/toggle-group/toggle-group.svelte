<script lang="ts">
    import { ToggleGroup as ToggleGroupPrimitive } from '@ui-sdk/svelte/toggle';
    import type { ComponentProps } from 'svelte';
    import type { ToggleVariants } from '@/components/ui/toggle';
    import { cn } from '@/lib/cn';
    import { setToggleGroup } from './context';

    let {
        class: className,
        variant,
        size,
        spacing = 2,
        orientation = 'horizontal',
        value = $bindable(),
        ...props
    }: ComponentProps<typeof ToggleGroupPrimitive> &
        ToggleVariants & { spacing?: number; orientation?: 'horizontal' | 'vertical' } = $props();

    setToggleGroup({
        get variant() {
            return variant;
        },
        get size() {
            return size;
        },
        get spacing() {
            return spacing;
        },
        get orientation() {
            return orientation;
        },
    });
</script>

<ToggleGroupPrimitive
    data-variant={variant}
    data-size={size}
    data-spacing={spacing}
    {orientation}
    style="--gap: {spacing}"
    class={cn(
        'group/toggle-group flex w-fit flex-row items-center gap-[--spacing(var(--gap))] rounded-lg data-[size=sm]:rounded-[min(var(--radius-md),10px)] data-vertical:flex-col data-vertical:items-stretch',
        className,
    )}
    bind:value
    {...props}
/>
