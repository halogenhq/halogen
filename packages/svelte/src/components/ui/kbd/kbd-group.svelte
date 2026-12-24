<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['kbd'] = $props();
</script>

<kbd data-slot="kbd-group" class={cn('inline-flex items-center gap-1', className)} {...props}>
    {@render children?.()}
</kbd>
