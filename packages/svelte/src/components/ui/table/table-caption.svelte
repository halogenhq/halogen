<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['caption'] = $props();
</script>

<caption data-slot="table-caption" class={cn('mt-4 text-sm text-muted-foreground', className)} {...props}>
    {@render children?.()}
</caption>
