<script lang="ts">
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import type { ComponentProps } from 'svelte';
    import { cn } from '@/lib/cn';
    import PaginationLink from './pagination-link.svelte';

    let {
        class: className,
        text = 'Next',
        ...props
    }: ComponentProps<typeof PaginationLink> & { text?: string } = $props();
</script>

<PaginationLink aria-label="Go to next page" size="default" class={cn('pe-1.5!', className)} {...props}>
    <span class="hidden sm:block">
        {text}
    </span>
    <ChevronRightIcon data-icon="inline-end" class="rtl:rotate-180" />
</PaginationLink>
