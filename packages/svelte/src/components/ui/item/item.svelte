<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const itemVariants = cva(
        'group/item flex w-full flex-wrap items-center rounded-lg border text-sm transition-colors duration-100 outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 [a]:transition-colors [a]:hover:bg-muted',
        {
            variants: {
                variant: {
                    default: 'border-transparent',
                    outline: 'border-border',
                    muted: 'border-transparent bg-muted/50',
                },
                size: {
                    default: 'gap-2.5 px-3 py-2.5',
                    sm: 'gap-2.5 px-3 py-2.5',
                    xs: 'gap-2 px-2.5 py-2 in-data-[slot=dropdown-menu-content]:p-0 in-data-[slot=menu-content]:p-0',
                },
            },
            defaultVariants: {
                variant: 'default',
                size: 'default',
            },
        },
    );

    export type ItemVariants = VariantProps<typeof itemVariants>;
</script>

<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import type { Render } from '@/types';

    let {
        class: className,
        variant = 'default',
        size = 'default',
        render,
        children,
        ...props
    }: SvelteHTMLElements['div'] & { render?: Render } & ItemVariants = $props();

    const bound = $derived({
        'data-slot': 'item',
        'data-variant': variant,
        'data-size': size,
        ...props,
        class: cn(itemVariants({ variant, size, className })),
    });
</script>

{#if render}{@render render({ props: bound, children })}{:else}<div {...bound}>{@render children?.()}</div>{/if}
