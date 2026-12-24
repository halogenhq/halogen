<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['td'] = $props();
</script>

<td
    data-slot="table-cell"
    class={cn('p-2 align-middle whitespace-nowrap [&:has([role=checkbox])]:pe-0', className)}
    {...props}
>
    {@render children?.()}
</td>
