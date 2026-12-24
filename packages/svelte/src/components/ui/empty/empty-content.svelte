<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div
    data-slot="empty-content"
    class={cn('flex w-full max-w-sm min-w-0 flex-col items-center gap-2.5 text-sm text-balance', className)}
    {...props}
>
    {@render children?.()}
</div>
