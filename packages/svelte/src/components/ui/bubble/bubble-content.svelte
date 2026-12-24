<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';
    import type { Render } from '@/types';

    let { class: className, render, children, ...props }: SvelteHTMLElements['div'] & { render?: Render } = $props();

    const bound = $derived({
        'data-slot': 'bubble-content',
        ...props,
        class: cn(
            'w-fit max-w-full min-w-0 overflow-hidden rounded-xl border border-transparent px-3 py-2 text-sm leading-relaxed wrap-break-word group-data-[align=end]/bubble:self-end [button]:text-left [button,a]:transition-colors [button,a]:outline-none [button,a]:focus-visible:border-ring [button,a]:focus-visible:ring-3 [button,a]:focus-visible:ring-ring/50',
            className,
        ),
    });
</script>

{#if render}{@render render({ props: bound, children })}{:else}<div {...bound}>{@render children?.()}</div>{/if}
