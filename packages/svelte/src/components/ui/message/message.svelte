<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        align = 'start',
        children,
        ...props
    }: SvelteHTMLElements['div'] & { align?: 'start' | 'end' } = $props();
</script>

<div
    data-slot="message"
    data-align={align}
    class={cn('group/message relative flex w-full min-w-0 gap-2 text-sm data-[align=end]:flex-row-reverse', className)}
    {...props}
>
    {@render children?.()}
</div>
