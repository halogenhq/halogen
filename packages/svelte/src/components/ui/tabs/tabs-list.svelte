<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const tabsListVariants = cva(
        'group/tabs-list inline-flex w-fit items-center justify-center rounded-lg p-[3px] text-muted-foreground group-data-horizontal/tabs:h-8 group-data-vertical/tabs:h-fit group-data-vertical/tabs:flex-col data-[variant=line]:rounded-none',
        {
            variants: {
                variant: {
                    default: 'bg-muted',
                    line: 'gap-1 bg-transparent',
                },
            },
            defaultVariants: {
                variant: 'default',
            },
        },
    );

    export type TabsListVariants = VariantProps<typeof tabsListVariants>;
</script>

<script lang="ts">
    import { TabsList as TabsListPrimitive } from '@ui-sdk/svelte/tabs';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        variant = 'default',
        ...props
    }: ComponentProps<typeof TabsListPrimitive> & TabsListVariants = $props();
</script>

<TabsListPrimitive data-variant={variant} class={cn(tabsListVariants({ variant }), className)} {...props} />
