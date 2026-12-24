<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import type { Render } from '@/types';

    let {
        render,
        size = 'md',
        isActive = false,
        class: className,
        children,
        ...props
    }: SvelteHTMLElements['a'] & {
        render?: Render;
    } & SvelteHTMLElements['a'] & {
            size?: 'sm' | 'md';
            isActive?: boolean;
        } = $props();

    const bound = $derived({
        'data-slot': 'sidebar-menu-sub-button',
        'data-sidebar': 'menu-sub-button',
        'data-size': size,
        'data-active': isActive ? '' : undefined,
        ...props,
        class: cn(
            'flex h-7 min-w-0 -translate-x-px items-center gap-2 overflow-hidden rounded-md px-2 text-sidebar-foreground ring-sidebar-ring outline-hidden group-data-[collapsible=icon]:hidden hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:ring-2 active:bg-sidebar-accent active:text-sidebar-accent-foreground disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 data-[size=md]:text-sm data-[size=sm]:text-xs data-active:bg-sidebar-accent data-active:text-sidebar-accent-foreground [&>span:last-child]:truncate [&>svg]:size-4 [&>svg]:shrink-0 [&>svg]:text-sidebar-accent-foreground',
            className,
        ),
    });
</script>

{#if render}{@render render({ props: bound, children })}{:else}<a {...bound}>{@render children?.()}</a>{/if}
