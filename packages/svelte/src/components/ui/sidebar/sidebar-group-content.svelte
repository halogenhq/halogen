<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div data-slot="sidebar-group-content" data-sidebar="group-content" class={cn('w-full text-sm', className)} {...props}>
    {@render children?.()}
</div>
