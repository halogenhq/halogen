<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import type { Render } from '@/types';

    let { class: className, render, children, ...props }: SvelteHTMLElements['a'] & { render?: Render } = $props();

    const bound = $derived({
        'data-slot': 'breadcrumb-link',
        ...props,
        class: cn('transition-colors hover:text-foreground', className),
    });
</script>

{#if render}{@render render({ props: bound, children })}{:else}<a {...bound}>{@render children?.()}</a>{/if}
