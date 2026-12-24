<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div
    data-slot="card-action"
    class={cn('col-start-2 row-span-2 row-start-1 self-start justify-self-end', className)}
    {...props}
>
    {@render children?.()}
</div>
