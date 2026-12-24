<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['tfoot'] = $props();
</script>

<tfoot
    data-slot="table-footer"
    class={cn('border-t bg-muted/50 font-medium [&>tr]:last:border-b-0', className)}
    {...props}
>
    {@render children?.()}
</tfoot>
