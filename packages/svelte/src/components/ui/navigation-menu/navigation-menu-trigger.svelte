<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const navigationMenuTriggerStyle = cva(
        'group/navigation-menu-trigger inline-flex h-9 w-max items-center justify-center rounded-lg px-2.5 py-1.5 text-sm font-medium transition-all outline-none hover:bg-muted focus:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-1 disabled:pointer-events-none disabled:opacity-50 data-popup-open:bg-muted/50 data-popup-open:hover:bg-muted data-open:bg-muted/50 data-open:hover:bg-muted data-open:focus:bg-muted',
    );

    export type NavigationMenuTriggerStyle = VariantProps<typeof navigationMenuTriggerStyle>;
</script>

<script lang="ts">
    import ChevronDownIcon from '@lucide/svelte/icons/chevron-down';
    import { NavigationMenuTrigger as NavigationMenuTriggerPrimitive } from '@ui-sdk/svelte/navigation-menu';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        children: content,
        ...props
    }: ComponentProps<typeof NavigationMenuTriggerPrimitive> = $props();
</script>

<NavigationMenuTriggerPrimitive class={cn(navigationMenuTriggerStyle(), 'group', className)} {...props}>
    {#snippet children(state)}
        {@render content?.(state)}{' '}<ChevronDownIcon
            class="relative top-px ms-1 size-3 transition duration-300 group-data-popup-open/navigation-menu-trigger:rotate-180 group-data-open/navigation-menu-trigger:rotate-180"
            aria-hidden="true"
        />
    {/snippet}
</NavigationMenuTriggerPrimitive>
