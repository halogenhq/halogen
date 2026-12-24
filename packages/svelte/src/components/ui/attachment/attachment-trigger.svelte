<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import type { Render } from '@/types';

    let {
        class: className,
        render,
        type,
        children,
        ...props
    }: SvelteHTMLElements['button'] & { render?: Render } = $props();

    const bound = $derived({
        'data-slot': 'attachment-trigger',
        type: render ? type : (type ?? 'button'),
        ...props,
        class: cn('absolute inset-0 z-10 outline-none', className),
    });
</script>

{#if render}{@render render({ props: bound, children })}{:else}<button {...bound}>{@render children?.()}</button>{/if}
