<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div data-slot="skeleton" class={cn('animate-pulse rounded-md bg-muted', className)} {...props}>
    {@render children?.()}
</div>
