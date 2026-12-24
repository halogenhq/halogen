<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['nav'] = $props();
</script>

<!-- svelte-ignore a11y_no_redundant_roles -->
<nav
    role="navigation"
    aria-label="pagination"
    data-slot="pagination"
    class={cn('mx-auto flex w-full justify-center', className)}
    {...props}
>
    {@render children?.()}
</nav>
