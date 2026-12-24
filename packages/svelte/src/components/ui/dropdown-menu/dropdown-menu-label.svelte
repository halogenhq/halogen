<script lang="ts">
    import { MenuGroupLabel as MenuGroupLabelPrimitive } from '@ui-sdk/svelte/menu';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        inset,
        ...props
    }: ComponentProps<typeof MenuGroupLabelPrimitive> & {
        inset?: boolean;
    } = $props();
</script>

<MenuGroupLabelPrimitive
    data-inset={inset}
    class={cn('px-1.5 py-1 text-xs font-medium text-muted-foreground data-inset:ps-7', className)}
    {...props}
/>
