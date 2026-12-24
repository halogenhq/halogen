<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div
    data-slot="card-title"
    class={cn('text-base leading-snug font-medium group-data-[size=sm]/card:text-sm', className)}
    {...props}
>
    {@render children?.()}
</div>
