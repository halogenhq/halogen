<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div data-slot="item-footer" class={cn('flex basis-full items-center justify-between gap-2', className)} {...props}>
    {@render children?.()}
</div>
