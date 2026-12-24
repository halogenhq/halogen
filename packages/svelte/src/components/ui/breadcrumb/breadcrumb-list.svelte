<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['ol'] = $props();
</script>

<ol
    data-slot="breadcrumb-list"
    class={cn('flex flex-wrap items-center gap-1.5 text-sm wrap-break-word text-muted-foreground', className)}
    {...props}
>
    {@render children?.()}
</ol>
