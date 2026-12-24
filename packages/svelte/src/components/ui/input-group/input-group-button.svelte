<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const inputGroupButtonVariants = cva('flex items-center gap-2 text-sm shadow-none', {
        variants: {
            size: {
                xs: "h-6 gap-1 rounded-[calc(var(--radius)-3px)] px-1.5 [&>svg:not([class*='size-'])]:size-3.5",
                sm: '',
                'icon-xs': 'size-6 rounded-[calc(var(--radius)-3px)] p-0 has-[>svg]:p-0',
                'icon-sm': 'size-8 p-0 has-[>svg]:p-0',
            },
        },
        defaultVariants: {
            size: 'xs',
        },
    });

    export type InputGroupButtonVariants = VariantProps<typeof inputGroupButtonVariants>;
</script>

<script lang="ts">
    import type { ComponentProps } from 'svelte';
    import { Button } from '@/components/ui/button';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        type = 'button',
        variant = 'ghost',
        size = 'xs',
        ...props
    }: ComponentProps<typeof Button> &
        InputGroupButtonVariants & {
            type?: 'button' | 'submit' | 'reset';
        } = $props();
</script>

<Button {type} data-size={size} {variant} class={cn(inputGroupButtonVariants({ size }), className)} {...props} />
