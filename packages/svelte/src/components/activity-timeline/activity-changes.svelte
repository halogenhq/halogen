<script module lang="ts">
    import type { ActivityChange } from '@halogenhq/core';

    // In characters. A longer value shows behind a toggle.
    const LONG_TEXT = 120;

    function isLong(change: ActivityChange): boolean {
        switch (change.component?.component) {
            case 'Textarea':
            case 'RichEditor':
            case 'MarkdownEditor':
            case 'CodeEditor':
            case 'KeyValue':
                return true;
            default:
                return [change.old, change.new].some((value) => typeof value === 'string' && value.length > LONG_TEXT);
        }
    }
</script>

<script lang="ts">
    import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
    import RotateCcwIcon from '@lucide/svelte/icons/rotate-ccw';
    import { Button } from '@/components/patterns/button';
    import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import ChangeValue from './change-value.svelte';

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

{#snippet before(change: ActivityChange)}
    <del class="min-w-0 text-muted-foreground decoration-muted-foreground/60">
        <ChangeValue {change} value={change.old} />
    </del>
{/snippet}

{#snippet after(change: ActivityChange)}
    <ins class="min-w-0 no-underline"><ChangeValue {change} value={change.new} /></ins>
{/snippet}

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
                    {#if change.masked}
                        <span class="text-muted-foreground italic">{t('activity.changed')}</span>
                    {:else if isLong(change)}
                        <Collapsible>
                            <CollapsibleTrigger>
                                {#snippet render({ props })}
                                    <Button variant="link" size="sm" {...props} class="h-auto p-0">
                                        {t('activity.show_change')}
                                    </Button>
                                {/snippet}
                            </CollapsibleTrigger>
                            <CollapsibleContent class="mt-1 grid gap-1">
                                {@render before(change)}
                                {@render after(change)}
                            </CollapsibleContent>
                        </Collapsible>
                    {:else}
                        <span class="flex flex-wrap items-center gap-x-2 gap-y-1">
                            {@render before(change)}
                            <ArrowRightIcon aria-hidden="true" class="size-3.5 text-muted-foreground rtl:rotate-180" />
                            {@render after(change)}
                        </span>
                    {/if}
                </dd>
            </div>
        {/each}
    </dl>
{/if}
