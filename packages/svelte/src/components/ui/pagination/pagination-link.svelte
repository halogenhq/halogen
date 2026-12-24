<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { Button, type ButtonVariants } from '@/components/ui/button';
    import { cn } from '@/lib/cn';

    let {
        class: className,
        isActive,
        size = 'icon',
        children,
        ...props
    }: SvelteHTMLElements['a'] & { isActive?: boolean; size?: ButtonVariants['size'] } = $props();
</script>

<Button variant={isActive ? 'outline' : 'ghost'} {size} class={cn(className)}>
    {#snippet render({ props: button })}
        <a
            {...button}
            aria-current={isActive ? 'page' : undefined}
            data-slot="pagination-link"
            data-active={isActive}
            {...props}
        >
            {@render children?.()}
        </a>
    {/snippet}
</Button>
