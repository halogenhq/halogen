<script lang="ts">
    import { isLocked, type SelectChoice } from '@halogenhq/core/choices';
    import type { Snippet } from 'svelte';
    import { FieldLabel } from '@/components/ui/field';
    import { SelectTrigger } from '@/components/ui/select';
    import { cn } from '@/lib/cn';
    import ChoiceAffix from './choice-affix.svelte';

    // A select that can't change shows no chevron, which offers nothing to open.
    let {
        choice,
        clears = false,
        onBlur,
        children,
    }: {
        choice: SelectChoice;
        // Whether a `ClearButton` sits before the chevron.
        clears?: boolean;
        onBlur?: () => void;
        children: Snippet;
    } = $props();
</script>

{#if choice.labelInside}
    <!-- A button holds no label, so the one tied to it is for screen readers. -->
    <FieldLabel for={choice.id} class="sr-only" data-field-control={choice.id}>{choice.labelInside}</FieldLabel>
{/if}
<!-- The input's text size on a phone, where a smaller one would zoom the page on focus. -->
<SelectTrigger
    id={choice.id}
    aria-invalid={choice.invalid}
    aria-describedby={choice.describedBy}
    class={cn('w-full max-md:text-base', isLocked(choice) && '[&>svg:last-child]:hidden')}
    onblur={onBlur}
>
    <span class={cn('flex min-w-0 flex-1 items-center gap-2', clears && 'pe-8')}>
        {#if choice.labelInside}
            <span aria-hidden="true" class="min-w-0 truncate font-medium text-foreground">{choice.labelInside}</span>
        {/if}
        <ChoiceAffix {choice} side="prefix" />
        {@render children()}
        <ChoiceAffix {choice} side="suffix" />
    </span>
</SelectTrigger>
