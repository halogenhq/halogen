<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const emptyMediaVariants = cva(
        'mb-2 flex shrink-0 items-center justify-center [&_svg]:pointer-events-none [&_svg]:shrink-0',
        {
            variants: {
                variant: {
                    default: 'bg-transparent',
                    icon: "flex size-8 shrink-0 items-center justify-center rounded-lg bg-muted text-foreground [&_svg:not([class*='size-'])]:size-4",
                },
            },
            defaultVariants: {
                variant: 'default',
            },
        },
    );

    export type EmptyMediaVariants = VariantProps<typeof emptyMediaVariants>;
</script>

<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        variant = 'default',
        children,
        ...props
    }: SvelteHTMLElements['div'] & EmptyMediaVariants = $props();
</script>

<div data-slot="empty-icon" data-variant={variant} class={cn(emptyMediaVariants({ variant, className }))} {...props}>
    {@render children?.()}
</div>
