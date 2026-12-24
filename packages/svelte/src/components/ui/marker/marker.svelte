<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const markerVariants = cva(
        "group/marker relative flex min-h-4 w-full items-center gap-2 text-start text-sm text-muted-foreground [&_svg:not([class*='size-'])]:size-4 [a]:underline [a]:underline-offset-3 [a]:hover:text-foreground",
        {
            variants: {
                variant: {
                    default: '',
                    separator:
                        'before:me-1 before:h-px before:min-w-0 before:flex-1 before:bg-border after:ms-1 after:h-px after:min-w-0 after:flex-1 after:bg-border',
                    border: 'border-b border-border pb-2',
                },
            },
        },
    );

    export type MarkerVariants = VariantProps<typeof markerVariants>;
</script>

<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import type { Render } from '@/types';

    let {
        class: className,
        variant = 'default',
        render,
        children,
        ...props
    }: SvelteHTMLElements['div'] & { render?: Render } & MarkerVariants = $props();

    const bound = $derived({
        'data-slot': 'marker',
        'data-variant': variant,
        ...props,
        class: cn(markerVariants({ variant, className })),
    });
</script>

{#if render}{@render render({ props: bound, children })}{:else}<div {...bound}>{@render children?.()}</div>{/if}
