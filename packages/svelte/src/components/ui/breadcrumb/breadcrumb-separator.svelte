<script lang="ts">
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { cn } from '@/lib/cn';

    let { children, class: className, ...props }: SvelteHTMLElements['li'] = $props();
</script>

<li
    data-slot="breadcrumb-separator"
    role="presentation"
    aria-hidden="true"
    class={cn('[&>svg]:size-3.5', className)}
    {...props}
>
    {#if children}{@render children()}{:else}<ChevronRightIcon class="rtl:rotate-180" />{/if}
</li>
