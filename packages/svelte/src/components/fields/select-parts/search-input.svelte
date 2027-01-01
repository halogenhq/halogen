<script lang="ts">
    import { hasSuffix, isLocked, hasPrefix, type SelectChoice } from '@halogenhq/core/choices';
    import XIcon from '@lucide/svelte/icons/x';
    import { ComboboxClear, ComboboxInput } from '@ui-sdk/svelte/combobox';
    import type { Snippet } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { InsideLabel } from '@/components/fields/field-label';
    import GroupControl from '@/components/fields/group-control.svelte';
    import { ComboboxTrigger } from '@/components/ui/combobox';
    import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
    import { useTranslator } from '@/lib/i18n';
    import ChoiceAffix from './choice-affix.svelte';

    // The input of a single combobox, after it its clear button and then its chevron, with `actions` before them, which
    // the registry's own input has no place for. The list opens beside its box, as wide as it.
    let {
        choice,
        input = $bindable(),
        onBlur,
        actions,
        ...props
    }: Omit<SvelteHTMLElements['div'], 'children' | 'class'> & {
        choice: SelectChoice;
        input: HTMLInputElement | null;
        onBlur?: () => void;
        actions?: Snippet;
    } = $props();
    const t = useTranslator();

    function holdInput(element: HTMLElement) {
        input = element as HTMLInputElement;
        return () => (input = null);
    }
</script>

<InputGroup {...props}>
    {#if choice.labelInside}<InsideLabel id={choice.id} label={choice.labelInside} />{/if}
    {#if hasPrefix(choice)}
        <InputGroupAddon align="inline-start"><ChoiceAffix {choice} side="prefix" /></InputGroupAddon>
    {/if}
    <ComboboxInput
        {@attach holdInput}
        id={choice.id}
        disabled={choice.disabled}
        aria-invalid={choice.invalid}
        aria-describedby={choice.describedBy}
        placeholder={isLocked(choice) && !choice.waiting ? undefined : choice.placeholder}
        onblur={onBlur}
    >
        {#snippet render({ props })}<GroupControl {...props} class="text-ellipsis" />{/snippet}
    </ComboboxInput>
    {#if !isLocked(choice) || hasSuffix(choice)}
        <InputGroupAddon align="inline-end">
            <ChoiceAffix {choice} side="suffix" />
            {#if !isLocked(choice)}
                {@render actions?.()}
                {#if choice.clearable}
                    <ComboboxClear aria-label={t('actions.clear')}>
                        {#snippet render({ props })}
                            <InputGroupButton {...props} size="icon-xs" variant="ghost"><XIcon /></InputGroupButton>
                        {/snippet}
                    </ComboboxClear>
                {/if}
                <ComboboxTrigger aria-label={t('forms.fields.select.show_options')} class="data-pressed:bg-transparent">
                    {#snippet render({ props, children, state })}
                        <InputGroupButton {...props} size="icon-xs" variant="ghost">
                            {@render children?.(state)}
                        </InputGroupButton>
                    {/snippet}
                </ComboboxTrigger>
            {/if}
        </InputGroupAddon>
    {/if}
</InputGroup>
