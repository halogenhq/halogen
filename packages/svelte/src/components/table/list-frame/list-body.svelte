<script lang="ts">
    import type { Snippet } from 'svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    // A sidebar of filters sits before or after the list where its region holds both, and behind the Filters button in a
    // narrower one.
    // The list's parts draw a line above them. A pixel up, the first line falls on the card's edge or on the tabs' line.
    let {
        isCard,
        side,
        children,
        sidebar,
    }: { isCard: boolean; side: 'start' | 'end' | null; children?: Snippet; sidebar?: Snippet } = $props();

    const t = useTranslator();
</script>

<div class={cn('flex min-w-0 flex-col', isCard ? '-mt-px' : 'gap-4', side && '@4xl/list:flex-row')}>
    {#if side}
        <aside
            class={cn(
                'hidden w-80 shrink-0 @4xl/list:block',
                isCard && 'border-e p-4',
                side === 'end' && cn('order-last', isCard && 'border-s border-e-0'),
            )}
            aria-label={t('table.filters.label')}
        >
            <!-- The padding holds the focus rings, which the scroll would cut. -->
            <div
                class="sticky top-[calc(var(--sticky-offset)+--spacing(3))] -m-1 max-h-[calc(100dvh-var(--sticky-offset)-var(--sticky-offset-bottom)-(--spacing(4)))] overflow-y-auto p-1"
            >
                {@render sidebar?.()}
            </div>
        </aside>
    {/if}
    <div class={cn('flex min-w-0 flex-1 flex-col', !isCard && 'gap-4')}>{@render children?.()}</div>
</div>
