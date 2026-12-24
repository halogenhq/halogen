<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const itemMediaVariants = cva(
        'flex shrink-0 items-center justify-center gap-2 group-has-data-[slot=item-description]/item:translate-y-0.5 group-has-data-[slot=item-description]/item:self-start [&_svg]:pointer-events-none',
        {
            variants: {
                variant: {
                    default: 'bg-transparent',
                    icon: "[&_svg:not([class*='size-'])]:size-4",
                    image: 'size-10 overflow-hidden rounded-sm group-data-[size=sm]/item:size-8 group-data-[size=xs]/item:size-6 [&_img]:size-full [&_img]:object-cover',
                },
            },
            defaultVariants: {
                variant: 'default',
            },
        },
    );

    export type ItemMediaVariants = VariantProps<typeof itemMediaVariants>;
</script>

<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        variant = 'default',
        children,
        ...props
    }: SvelteHTMLElements['div'] & ItemMediaVariants = $props();
</script>

<div data-slot="item-media" data-variant={variant} class={cn(itemMediaVariants({ variant, className }))} {...props}>
    {@render children?.()}
</div>
