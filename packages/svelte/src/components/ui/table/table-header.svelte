<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['thead'] = $props();
</script>

<thead data-slot="table-header" class={cn('[&_tr]:border-b', className)} {...props}>
    {@render children?.()}
</thead>
