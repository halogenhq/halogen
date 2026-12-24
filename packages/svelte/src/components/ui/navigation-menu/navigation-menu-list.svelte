<script lang="ts">
    import { NavigationMenuList as NavigationMenuListPrimitive } from '@ui-sdk/svelte/navigation-menu';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof NavigationMenuListPrimitive> = $props();
</script>

<NavigationMenuListPrimitive
    class={cn('group flex flex-1 list-none items-center justify-center gap-0', className)}
    {...props}
/>
