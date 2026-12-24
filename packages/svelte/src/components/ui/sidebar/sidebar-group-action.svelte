<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import type { Render } from '@/types';

    let {
        class: className,
        render,
        children,
        ...props
    }: SvelteHTMLElements['button'] & {
        render?: Render;
    } & SvelteHTMLElements['button'] = $props();

    const bound = $derived({
        'data-slot': 'sidebar-group-action',
        'data-sidebar': 'group-action',
        ...props,
        class: cn(
            'absolute top-3.5 right-3 flex aspect-square w-5 items-center justify-center rounded-md p-0 text-sidebar-foreground ring-sidebar-ring outline-hidden transition-transform group-data-[collapsible=icon]:hidden after:absolute after:-inset-2 hover:bg-sidebar-accent hover:text-sidebar-accent-foreground focus-visible:ring-2 md:after:hidden [&>svg]:size-4 [&>svg]:shrink-0',
            className,
        ),
    });
</script>

{#if render}{@render render({ props: bound, children })}{:else}<button {...bound}>{@render children?.()}</button>{/if}
