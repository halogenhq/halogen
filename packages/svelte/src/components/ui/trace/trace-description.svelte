<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['span'] = $props();
</script>

<span data-slot="trace-description" class={cn('shrink-0 text-muted-foreground/70 tabular-nums', className)} {...props}>
    {@render children?.()}
</span>
