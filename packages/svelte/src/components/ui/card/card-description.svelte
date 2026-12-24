<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div data-slot="card-description" class={cn('text-sm text-muted-foreground', className)} {...props}>
    {@render children?.()}
</div>
