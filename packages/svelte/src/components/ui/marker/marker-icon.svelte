<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['span'] = $props();
</script>

<span
    data-slot="marker-icon"
    aria-hidden="true"
    class={cn("size-4 shrink-0 [&_svg:not([class*='size-'])]:size-4", className)}
    {...props}
>
    {@render children?.()}
</span>
