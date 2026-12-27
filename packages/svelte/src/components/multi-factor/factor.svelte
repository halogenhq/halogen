<script lang="ts">
    import type { Snippet } from 'svelte';
    import StatusBadge from '@/components/patterns/status-badge.svelte';
    import { useTranslator } from '@/lib/i18n';

    // The icon stays beside the name at every width, and the buttons go under the text in a narrow card.
    let {
        icon,
        title,
        description,
        details,
        rows,
        isEnabled,
        children,
    }: {
        icon: Snippet;
        title: string;
        description?: string;
        details?: Snippet;
        // Under both, as wide as the row.
        rows?: Snippet;
        isEnabled?: boolean;
        children?: Snippet;
    } = $props();
    const t = useTranslator();
</script>

<div class="flex items-start gap-3 px-(--card-spacing) py-4 first:pt-0 last:pb-0">
    <span class="mt-0.5 text-muted-foreground" aria-hidden="true">{@render icon()}</span>
    <div class="flex min-w-0 flex-1 flex-col gap-3">
        <div class="flex flex-col gap-3 @lg:flex-row @lg:items-start">
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                <div class="flex flex-wrap items-center gap-x-2 gap-y-1">
                    <span class="text-sm font-medium">{title}</span>
                    {#if isEnabled !== undefined}
                        <StatusBadge color={isEnabled ? 'success' : 'gray'}>
                            {t(isEnabled ? 'auth.multi_factor.on' : 'auth.multi_factor.off')}
                        </StatusBadge>
                    {/if}
                </div>
                {#if description}<p class="text-sm text-muted-foreground">{description}</p>{/if}
                {@render details?.()}
            </div>
            <div class="flex flex-wrap gap-2">{@render children?.()}</div>
        </div>
        {@render rows?.()}
    </div>
</div>
