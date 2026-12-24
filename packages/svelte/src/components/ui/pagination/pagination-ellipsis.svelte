<script lang="ts">
    import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: SvelteHTMLElements['span'] = $props();
</script>

<span
    aria-hidden="true"
    data-slot="pagination-ellipsis"
    class={cn("flex size-8 items-center justify-center [&_svg:not([class*='size-'])]:size-4", className)}
    {...props}
>
    <EllipsisIcon />
    <span class="sr-only"> More pages </span>
</span>
