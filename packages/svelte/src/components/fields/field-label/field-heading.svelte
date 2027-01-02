<script module lang="ts">
    const ROW = 'flex min-h-5 flex-wrap items-center justify-between gap-x-2 gap-y-1';
    // A fieldset colours nothing when it's invalid, where a field colours its label. The legend is no flex item, so its
    // margin alone sets it as far over the control as a label's gap.
    const LEGEND = 'mb-2 [[data-invalid=true]>&]:text-destructive';
    const TIP =
        'inline-flex rounded-sm hover:text-foreground focus-visible:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring';
</script>

<script lang="ts">
    import { colorClass, hintId, showsRequiredMark, type FieldBase } from '@halogenhq/core';
    import { hasHint } from '@halogenhq/core/form-control';
    import { ENTRY_LABEL } from '@halogenhq/core/value-look';
    import { HintActions, useIsViewPage } from '@/components/fields/form-actions';
    import Icon from '@/components/icon.svelte';
    import { useLiveFields } from '@/components/presence-avatars';
    import { FieldLabel, FieldLegend } from '@/components/ui/field';
    import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
    import { cn } from '@/lib/cn';
    import { ASTERISK, MARK } from './context';
    import LabelSlot from './label-slot.svelte';
    import LiveIndicators from './live-indicators.svelte';
    import NoteHtml from './note-html.svelte';
    import RequiredMark from './required-mark.svelte';

    let {
        component,
        id,
        legendId,
        class: className,
    }: {
        component: FieldBase;
        id: string;
        // Names a group of controls, such as a radio's, with a legend instead of a label. A legend stays its fieldset's
        // first child, so the hint follows it rather than sharing its row.
        legendId?: string;
        class?: string;
    } = $props();

    const viewing = useIsViewPage();
    const live = useLiveFields();
    const labelClass = $derived(cn(component.hiddenLabel && 'sr-only', viewing.current && ENTRY_LABEL, className));
    const isRequired = $derived(showsRequiredMark(component));
    const isLive = $derived(!!live && (live.focusedOn(id).length > 0 || !!live.conflictOf(id)));
    const hasSlots = $derived(!!component.afterLabel?.length || isLive);
    const hasNote = $derived(hasHint(component) || !!component.hintActions?.length);
</script>

{#snippet label()}
    <FieldLabel for={id} class={labelClass} data-field-control={id}>{component.label}</FieldLabel>
{/snippet}

{#snippet slots()}
    {#if hasSlots}
        <span class="flex h-5 items-center gap-1.5">
            {#each component.afterLabel ?? [] as content, index (index)}
                {#if content.type === 'text'}<LabelSlot {content} />{/if}
            {/each}
            {#if live && isLive}<LiveIndicators {live} {id} label={component.label} />{/if}
        </span>
    {/if}
{/snippet}

{#snippet note()}
    {#if hasNote}
        <span class="flex min-h-5 flex-wrap items-center gap-x-2 gap-y-1">
            {#if hasHint(component)}
                <span
                    id={hintId(id)}
                    data-field-note=""
                    class={cn(
                        'flex items-center gap-1 text-sm',
                        component.hintColor ? colorClass(component.hintColor, 'text') : 'text-muted-foreground',
                    )}
                >
                    {#if component.hintIcon && component.hintIconTooltip}
                        <Tooltip toggleable type="label">
                            <TooltipTrigger class={TIP}>
                                <Icon name={component.hintIcon} aria-hidden="true" class="size-3.5" />
                            </TooltipTrigger>
                            <TooltipContent>{component.hintIconTooltip}</TooltipContent>
                        </Tooltip>
                    {:else if component.hintIcon}
                        <Icon name={component.hintIcon} aria-hidden="true" class="size-3.5" />
                    {/if}
                    {#if component.hintHtml}<NoteHtml html={component.hintHtml} />{:else}{component.hint}{/if}
                </span>
            {/if}
            <HintActions actions={component.hintActions} />
        </span>
    {/if}
{/snippet}

<!-- The mark sits outside the label, so the control's name stays the label's words. The row is one label line high, so
that the controls of a row of fields start at one height, and a hint that doesn't fit beside the label wraps under it,
from its start, rather than over the control. -->
{#if legendId}
    <FieldLegend id={legendId} variant="label" class={cn(LEGEND, labelClass)} data-field-control={id}>
        {component.label}{#if isRequired}<span aria-hidden="true" class={MARK}>{ASTERISK}</span>{/if}
    </FieldLegend>
    {#if isRequired}
        <span class="sr-only"><RequiredMark /></span>
    {/if}
    {#if hasSlots || hasNote}
        <div class={ROW}>
            {@render slots()}
            {@render note()}
        </div>
    {/if}
{:else if component.hiddenLabel && !isRequired && !hasSlots && !hasNote}
    {@render label()}
{:else}
    <div class={ROW}>
        <span class="flex items-center gap-2">
            <span class="flex items-baseline">
                {@render label()}{#if isRequired}<RequiredMark />{/if}
            </span>
            {@render slots()}
        </span>
        {@render note()}
    </div>
{/if}
