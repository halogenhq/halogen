<script lang="ts">
    import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { class: className, ...props }: SvelteHTMLElements['span'] = $props();
</script>

<span
    data-slot="breadcrumb-ellipsis"
    role="presentation"
    aria-hidden="true"
    class={cn('flex size-5 items-center justify-center [&>svg]:size-4', className)}
    {...props}
>
    <EllipsisIcon />
    <span class="sr-only"> More </span>
</span>
