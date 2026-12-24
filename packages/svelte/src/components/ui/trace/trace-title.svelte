<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['span'] = $props();
</script>

<span data-slot="trace-title" class={cn('min-w-0 truncate motion-reduce:shimmer-none', className)} {...props}>
    {@render children?.()}
</span>
