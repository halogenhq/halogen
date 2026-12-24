<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['ul'] = $props();
</script>

<ul
    data-slot="sidebar-menu-sub"
    data-sidebar="menu-sub"
    class={cn(
        'mx-3.5 flex min-w-0 translate-x-px rtl:-translate-x-px flex-col gap-1 border-s border-sidebar-border px-2.5 py-0.5 group-data-[collapsible=icon]:hidden',
        className,
    )}
    {...props}
>
    {@render children?.()}
</ul>
