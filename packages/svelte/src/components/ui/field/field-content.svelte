<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div
    data-slot="field-content"
    class={cn('group/field-content flex flex-1 flex-col gap-0.5 leading-snug', className)}
    {...props}
>
    {@render children?.()}
</div>
