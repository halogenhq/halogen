<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['li'] = $props();
</script>

<li data-slot="breadcrumb-item" class={cn('inline-flex items-center gap-1', className)} {...props}>
    {@render children?.()}
</li>
