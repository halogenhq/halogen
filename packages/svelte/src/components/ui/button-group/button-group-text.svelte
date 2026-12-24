<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import type { Render } from '@/types';

    let { class: className, render, children, ...props }: SvelteHTMLElements['div'] & { render?: Render } = $props();

    const bound = $derived({
        'data-slot': 'button-group-text',
        ...props,
        class: cn(
            "flex items-center gap-2 rounded-lg border bg-muted px-2.5 text-sm font-medium [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-4",
            className,
        ),
    });
</script>

{#if render}{@render render({ props: bound, children })}{:else}<div {...bound}>{@render children?.()}</div>{/if}
