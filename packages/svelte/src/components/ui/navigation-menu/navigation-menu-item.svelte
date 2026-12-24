<script lang="ts">
    import { NavigationMenuItem as NavigationMenuItemPrimitive } from '@ui-sdk/svelte/navigation-menu';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: ComponentProps<typeof NavigationMenuItemPrimitive> = $props();
</script>

<NavigationMenuItemPrimitive class={cn('relative', className)} {...props} />
