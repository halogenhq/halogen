<script module lang="ts">
    import type { ActivityChange } from '@halogenhq/core';
</script>

<script lang="ts">
    import RotateCcwIcon from '@lucide/svelte/icons/rotate-ccw';
    import { Button } from '@/components/patterns/button';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import ChangeDetail from './change-detail.svelte';

    // Each value is formatted as the record's View page formats the field. One that the model keeps secret reads
    // "changed".
    let {
        changes,
        class: className,
        onRestore,
    }: {
        changes: ActivityChange[];
        class?: string;
        // Restores one change, which the timeline offers on each that the viewer may restore.
        onRestore?: (field: string) => void;
    } = $props();
    const t = useTranslator();
</script>

{#if changes.length > 0}
    <dl class={cn('grid gap-2 text-sm', className)}>
        {#each changes as change (change.field)}
            <!-- The gap keeps a value clear of the restore button above it, as WCAG 2.5.8 asks of a small target. -->
            <div class={cn('min-w-0', onRestore && 'grid gap-1')}>
                <dt class="flex items-center gap-1 text-xs font-medium text-muted-foreground">
                    {change.label}
                    {#if onRestore && change.restorable}
                        <Button
                            variant="ghost"
                            size="icon-xs"
                            aria-label={t('activity.restore.field', { label: change.label })}
                            title={t('activity.restore.field', { label: change.label })}
                            onclick={() => onRestore(change.field)}
                        >
                            <RotateCcwIcon aria-hidden="true" />
                        </Button>
                    {/if}
                </dt>
                <dd class="min-w-0">
                    <ChangeDetail {change} />
                </dd>
            </div>
        {/each}
    </dl>
{/if}
