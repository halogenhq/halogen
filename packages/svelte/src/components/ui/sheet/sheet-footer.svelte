<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div data-slot="sheet-footer" class={cn('mt-auto flex flex-col gap-2 p-4', className)} {...props}>
    {@render children?.()}
</div>
