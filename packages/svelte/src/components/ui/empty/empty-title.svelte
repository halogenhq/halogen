<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div data-slot="empty-title" class={cn('text-sm font-medium tracking-tight', className)} {...props}>
    {@render children?.()}
</div>
