<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const codeBlockVariants = cva(
        'group/code-block relative flex w-full min-w-0 flex-col overflow-hidden rounded-lg text-sm has-[>[data-slot=code-block-content]:focus-visible]:ring-3 has-[>[data-slot=code-block-content]:focus-visible]:ring-ring/50 data-[size=sm]:text-xs',
        {
            variants: {
                variant: {
                    default:
                        'border border-input text-foreground has-[>[data-slot=code-block-content]:focus-visible]:border-ring dark:bg-input/30',
                    destructive: 'border border-destructive/30 text-destructive dark:border-destructive/40',
                },
            },
            defaultVariants: {
                variant: 'default',
            },
        },
    );

    export type CodeBlockVariants = VariantProps<typeof codeBlockVariants>;
</script>

<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        variant = 'default',
        size = 'default',
        children,
        ...props
    }: SvelteHTMLElements['div'] & CodeBlockVariants & { size?: 'default' | 'sm' } = $props();
</script>

<div
    data-slot="code-block"
    data-variant={variant}
    data-size={size}
    class={cn(codeBlockVariants({ variant }), className)}
    {...props}
>
    {@render children?.()}
</div>
