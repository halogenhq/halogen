<script module lang="ts">
    export interface FilterChip {
        key: string;
        label: string;
        // Removes what the chip says, or `null` for a chip that stays, as a fixed filter's.
        onRemove?: (() => void) | null;
        class?: string;
    }
</script>

<script lang="ts" generics="Chip extends FilterChip">
    import { passChipFocus } from '@halogenhq/core/table';
    import XIcon from '@lucide/svelte/icons/x';
    import type { Snippet } from 'svelte';
    import { Button } from '@/components/patterns/button';
    import { badgeVariants } from '@/components/ui/badge';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';

    let { chips, editor }: { chips: Chip[]; editor?: Snippet<[Chip, Snippet]> } = $props();
    const t = useTranslator();
</script>

<ul class="flex min-w-0 flex-wrap items-center gap-1.5 pointer-coarse:gap-y-2" aria-label={t('table.filters.label')}>
    {#each chips as chip (chip.key)}
        {#snippet label()}<span class="min-w-0 truncate">{chip.label}</span>{/snippet}
        <li
            class={cn(
                badgeVariants({ variant: 'outline' }),
                'relative h-6 max-w-full justify-start overflow-visible pe-0.5 pointer-coarse:h-9',
                chip.class,
            )}
        >
            {#if editor}{@render editor(chip, label)}{:else}{@render label()}{/if}
            {#if chip.onRemove}
                <Button
                    variant="ghost"
                    size="icon-xs"
                    class="size-5 rounded-full"
                    aria-label={t('table.filters.remove', { indicator: chip.label })}
                    data-filter-chip-remove=""
                    onclick={(event: MouseEvent) => {
                        passChipFocus(event.currentTarget as HTMLElement);
                        chip.onRemove?.();
                    }}
                >
                    <XIcon aria-hidden="true" />
                </Button>
            {/if}
        </li>
    {/each}
</ul>
