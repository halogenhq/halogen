<script lang="ts">
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, children, ...props }: SvelteHTMLElements['span'] = $props();
</script>

<span
    data-slot="breadcrumb-page"
    role="link"
    aria-disabled="true"
    aria-current="page"
    class={cn('font-normal text-foreground', className)}
    {...props}
>
    {@render children?.()}
</span>
