<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div data-slot="item-actions" class={cn('flex items-center gap-2', className)} {...props}>{@render children?.()}</div>
