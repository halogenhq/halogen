<script module lang="ts">
    import { cva, type VariantProps } from 'class-variance-authority';

    export const fieldVariants = cva('group/field flex w-full gap-2 data-[invalid=true]:text-destructive', {
        variants: {
            orientation: {
                vertical: 'flex-col *:not-[:where([popover])]:w-full [&>.sr-only]:w-auto',
                horizontal:
                    'flex-row items-center has-[>[data-slot=field-content]]:items-start *:data-[slot=field-label]:flex-auto has-[>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px',
                responsive:
                    'flex-col *:not-[:where([popover])]:w-full @md/field-group:flex-row @md/field-group:items-center @md/field-group:*:not-[:where([popover])]:w-auto @md/field-group:has-[>[data-slot=field-content]]:items-start @md/field-group:*:data-[slot=field-label]:flex-auto [&>.sr-only]:w-auto @md/field-group:has-[>[data-slot=field-content]]:[&>[role=checkbox],[role=radio]]:mt-px',
            },
        },
        defaultVariants: {
            orientation: 'vertical',
        },
    });

    export type FieldVariants = VariantProps<typeof fieldVariants>;
</script>

<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        orientation = 'vertical',
        children,
        ...props
    }: SvelteHTMLElements['div'] & FieldVariants = $props();
</script>

<div
    role="group"
    data-slot="field"
    data-orientation={orientation}
    class={cn(fieldVariants({ orientation }), className)}
    {...props}
>
    {@render children?.()}
</div>
