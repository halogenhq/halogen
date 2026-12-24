<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['div'] = $props();
</script>

<div
    data-slot="sidebar-group"
    data-sidebar="group"
    class={cn('relative flex w-full min-w-0 flex-col p-2', className)}
    {...props}
>
    {@render children?.()}
</div>
