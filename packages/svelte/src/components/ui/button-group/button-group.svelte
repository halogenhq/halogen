<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const buttonGroupVariants = cva(
        "flex w-fit items-stretch *:focus-visible:relative *:focus-visible:z-10 has-[>[data-slot=button-group]]:gap-2 has-[select[aria-hidden=true]:last-child]:[&>[data-slot=select-trigger]:last-of-type]:rounded-e-lg [&>[data-slot=select-trigger]:not([class*='w-'])]:w-fit [&>input]:flex-1",
        {
            variants: {
                orientation: {
                    horizontal:
                        '[&>[data-slot]:not(:has(~[data-slot]))]:rounded-e-lg! [&>[data-slot]:not([popover])]:rounded-e-none [&>[data-slot]:not([popover]):not(:has(~[data-slot]:not([popover])))]:rounded-e-lg! [&>[data-slot]~[data-slot]:not([popover])]:rounded-s-none [&>[data-slot]~[data-slot]:not([popover])]:border-s-0',
                    vertical:
                        'flex-col [&>[data-slot]:not(:has(~[data-slot]))]:rounded-b-lg! [&>[data-slot]:not([popover])]:rounded-b-none [&>[data-slot]:not([popover]):not(:has(~[data-slot]:not([popover])))]:rounded-b-lg! [&>[data-slot]~[data-slot]:not([popover])]:rounded-t-none [&>[data-slot]~[data-slot]:not([popover])]:border-t-0',
                },
            },
            defaultVariants: {
                orientation: 'horizontal',
            },
        },
    );

    export type ButtonGroupVariants = VariantProps<typeof buttonGroupVariants>;
</script>

<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        orientation,
        children,
        ...props
    }: SvelteHTMLElements['div'] & ButtonGroupVariants = $props();
</script>

<div
    role="group"
    data-slot="button-group"
    data-orientation={orientation}
    class={cn(buttonGroupVariants({ orientation }), className)}
    {...props}
>
    {@render children?.()}
</div>
