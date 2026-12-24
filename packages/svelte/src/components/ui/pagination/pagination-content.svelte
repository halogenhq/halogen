<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['ul'] = $props();
</script>

<ul data-slot="pagination-content" class={cn('flex items-center gap-0.5', className)} {...props}>
    {@render children?.()}
</ul>
