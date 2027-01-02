<script lang="ts">
    import type { Paginator } from '@halogenhq/core';
    import { pageTurn, type PageChange } from '@halogenhq/core/table';
    import { Button } from '@/components/patterns/button';
    import { PaginationEllipsis, PaginationItem } from '@/components/ui/pagination';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    let { records, onTurn }: { records: Paginator; onTurn: (changes: PageChange) => void } = $props();

    const t = useTranslator();
    // The first and last links are the previous and next pages, which have their own buttons.
    const links = $derived(records.links.slice(1, -1));
</script>

{#each links as link, index (link.page ?? `gap-${index}`)}
    <PaginationItem class="hidden @5xl:block">
        {#if link.page}
            {const page = $derived(link.page)}
            <Button
                class={cn('min-w-8', !link.active && 'text-muted-foreground')}
                variant={link.active ? 'outline' : 'ghost'}
                aria-label={t('table.pagination.go_to_page', { page })}
                aria-current={link.active ? 'page' : undefined}
                onclick={() => !link.active && onTurn(pageTurn(records, page!))}
            >
                {page}
            </Button>
        {:else}
            <PaginationEllipsis />
        {/if}
    </PaginationItem>
{/each}
