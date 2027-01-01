<script lang="ts">
    import { isLocked, type SelectChoice } from '@halogenhq/core/choices';
    import type { Snippet } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import ValueChips, { CHIPS_BOX } from '@/components/fields/value-chips.svelte';
    import { ComboboxChips, ComboboxChipsInput } from '@/components/ui/combobox';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import ChoiceAffix from './choice-affix.svelte';

    let {
        choice,
        label,
        onReorder,
        onBlur,
        actions,
        ...props
    }: Omit<SvelteHTMLElements['div'], 'children' | 'class'> & {
        choice: SelectChoice;
        label: (key: string) => string;
        onReorder: (keys: string[]) => void;
        onBlur?: () => void;
        actions?: Snippet;
    } = $props();
    const t = useTranslator();
    const locked = $derived(isLocked(choice));
</script>

<ComboboxChips {...props} class={cn(CHIPS_BOX, choice.disabled && 'opacity-50')}>
    <ChoiceAffix {choice} side="prefix" />
    <ValueChips
        nameOf={label}
        removeLabel={locked ? undefined : (name) => t('forms.fields.select.remove', { label: name })}
        reorderable={!locked && choice.reorderable}
        buttons
        {onReorder}
    >
        {#snippet children(value)}{label(value)}{/snippet}
    </ValueChips>
    <ComboboxChipsInput
        id={choice.id}
        disabled={choice.disabled}
        aria-invalid={choice.invalid}
        aria-describedby={choice.describedBy}
        placeholder={locked && !choice.waiting ? undefined : choice.placeholder}
        class="placeholder:text-muted-foreground max-md:text-base"
        onblur={onBlur}
    />
    {#if !locked}{@render actions?.()}{/if}
    <ChoiceAffix {choice} side="suffix" />
</ComboboxChips>
