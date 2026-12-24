<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import type { Render } from '@/types';

    let {
        class: className,
        render,
        children,
        ...props
    }: SvelteHTMLElements['div'] & {
        render?: Render;
    } & SvelteHTMLElements['div'] = $props();

    const bound = $derived({
        'data-slot': 'sidebar-group-label',
        'data-sidebar': 'group-label',
        ...props,
        class: cn(
            'flex h-8 shrink-0 items-center rounded-md px-2 text-xs font-medium text-sidebar-foreground/70 ring-sidebar-ring outline-hidden transition-[margin,opacity] duration-200 ease-linear group-data-[collapsible=icon]:-mt-8 group-data-[collapsible=icon]:opacity-0 focus-visible:ring-2 [&>svg]:size-4 [&>svg]:shrink-0',
            className,
        ),
    });
</script>

{#if render}{@render render({ props: bound, children })}{:else}<div {...bound}>{@render children?.()}</div>{/if}
