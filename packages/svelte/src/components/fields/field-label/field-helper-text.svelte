<script lang="ts">
    import { descriptionId, type FieldBase } from '@halogenhq/core';
    import { hasHelperText } from '@halogenhq/core/form-control';
    import { FieldDescription } from '@/components/ui/field';
    import CharacterCount from './character-count.svelte';
    import LabelSlot from './label-slot.svelte';
    import NoteHtml from './note-html.svelte';

    // Under the id that `descriptionId` gives, so that the control is described by it. The character count ends its row.
    let {
        component,
        id,
        value,
    }: { component: FieldBase & { maxLength?: number | null }; id: string; value?: unknown } = $props();
    const hasHelper = $derived(hasHelperText(component));
    const counts = $derived(hasHelper && component.belowContent?.some(({ type }) => type === 'characterCount'));
    const below = $derived(
        (component.belowContent ?? []).filter(({ type }) => !hasHelper || type !== 'characterCount'),
    );
</script>

{#snippet helper()}
    <FieldDescription id={descriptionId(id)} data-field-note="" class="min-w-0 flex-1">
        {#if component.helperTextHtml}
            <NoteHtml html={component.helperTextHtml} />
        {:else}
            {component.helperText}
        {/if}
    </FieldDescription>
{/snippet}

{#if counts}
    <div class="flex items-baseline gap-3 text-sm text-muted-foreground">
        {@render helper()}
        <CharacterCount {value} max={component.maxLength} />
    </div>
{:else if hasHelper}
    {@render helper()}
{/if}
{#if below.length > 0}
    <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-muted-foreground">
        {#each below as content, index (index)}
            {#if content.type === 'characterCount'}
                <CharacterCount {value} max={component.maxLength} />
            {:else}
                <LabelSlot {content} />
            {/if}
        {/each}
    </div>
{/if}
