<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['li'] = $props();
</script>

<li
    data-slot="sidebar-menu-sub-item"
    data-sidebar="menu-sub-item"
    class={cn('group/menu-sub-item relative', className)}
    {...props}
>
    {@render children?.()}
</li>
