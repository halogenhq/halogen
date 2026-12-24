<script lang="ts">
    import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';
    import PaginationLink from './pagination-link.svelte';

    let {
        class: className,
        text = 'Previous',
        ...props
    }: ComponentProps<typeof PaginationLink> & { text?: string } = $props();
</script>

<PaginationLink aria-label="Go to previous page" size="default" class={cn('ps-1.5!', className)} {...props}>
    <ChevronLeftIcon data-icon="inline-start" class="rtl:rotate-180" />
    <span class="hidden sm:block">
        {text}
    </span>
</PaginationLink>
