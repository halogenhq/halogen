<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div
    data-slot="field-label"
    class={cn(
        'flex w-fit items-center gap-2 text-sm font-medium group-data-[disabled=true]/field:opacity-50',
        className,
    )}
    {...props}
>
    {@render children?.()}
</div>
