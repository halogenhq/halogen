<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div data-slot="empty-header" class={cn('flex max-w-sm flex-col items-center gap-2', className)} {...props}>
    {@render children?.()}
</div>
