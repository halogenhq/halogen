<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div data-slot="message-group" class={cn('flex min-w-0 flex-col gap-2', className)} {...props}>
    {@render children?.()}
</div>
