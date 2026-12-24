<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['nav'] = $props();
</script>

<nav aria-label="breadcrumb" data-slot="breadcrumb" class={cn(className)} {...props}>{@render children?.()}</nav>
