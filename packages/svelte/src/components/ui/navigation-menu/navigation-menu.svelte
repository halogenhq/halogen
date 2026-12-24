<script lang="ts">
    import {
        NavigationMenu as NavigationMenuPrimitive,
        type NavigationMenuViewport,
    } from '@ui-sdk/svelte/navigation-menu';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';
    import NavigationMenuPositioner from './navigation-menu-positioner.svelte';

    let {
        align = 'start',
        class: className,
        children: content,
        value = $bindable(),
        ...props
    }: ComponentProps<typeof NavigationMenuPrimitive> &
        Pick<ComponentProps<typeof NavigationMenuViewport>, 'align'> = $props();
</script>

<NavigationMenuPrimitive
    class={cn('group/navigation-menu relative flex max-w-max flex-1 items-center justify-center', className)}
    bind:value
    {...props}
>
    {#snippet children(state)}
        {@render content?.(state)}
        <NavigationMenuPositioner {align} />
    {/snippet}
</NavigationMenuPrimitive>
