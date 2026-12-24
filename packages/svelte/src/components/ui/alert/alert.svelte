<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const alertVariants = cva(
        "group/alert relative grid w-full gap-0.5 rounded-lg border px-2.5 py-2 text-start text-sm has-data-[slot=alert-action]:relative has-data-[slot=alert-action]:pe-18 has-[>svg]:grid-cols-[auto_1fr] has-[>svg]:gap-x-2 *:[svg]:row-span-2 *:[svg]:translate-y-0.5 *:[svg]:text-current *:[svg:not([class*='size-'])]:size-4",
        {
            variants: {
                variant: {
                    default: 'bg-card text-card-foreground',
                    destructive:
                        'bg-card text-destructive *:data-[slot=alert-description]:text-destructive/90 *:[svg]:text-current',
                },
            },
            defaultVariants: {
                variant: 'default',
            },
        },
    );

    export type AlertVariants = VariantProps<typeof alertVariants>;
</script>

<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, variant, children, ...props }: SvelteHTMLElements['div'] & AlertVariants = $props();
</script>

<div data-slot="alert" role="alert" class={cn(alertVariants({ variant }), className)} {...props}>
    {@render children?.()}
</div>
