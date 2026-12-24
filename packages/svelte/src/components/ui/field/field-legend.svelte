<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        variant = 'legend',
        children,
        ...props
    }: SvelteHTMLElements['legend'] & { variant?: 'legend' | 'label' } = $props();
</script>

<legend
    data-slot="field-legend"
    data-variant={variant}
    class={cn('mb-1.5 font-medium data-[variant=label]:text-sm data-[variant=legend]:text-base', className)}
    {...props}
>
    {@render children?.()}
</legend>
