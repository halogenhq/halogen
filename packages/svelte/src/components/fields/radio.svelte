<script lang="ts">
    import { errorId, type FieldProps, type Radio } from '@halogenhq/core';
    import { toKey, type OptionsNotice } from '@halogenhq/core/choices';
    import { gridColumns } from '@halogenhq/core/grid';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { ChoiceGrid } from '@/components/fields/grid';
    import { FieldDescription, FieldError, FieldSet } from '@/components/ui/field';
    import { RadioGroup } from '@/components/ui/radio-group';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { booleanOptions } from './boolean-options';
    import RadioOption from './radio-option.svelte';

    // The value is the checked option's, a boolean for a `boolean` radio, or `null`, as a select with no choice has.
    let {
        id,
        component,
        value,
        error,
        disabled,
        onChange,
        onBlur,
        ariaDescribedBy,
        notice,
    }: FieldProps<Radio> & { notice?: OptionsNotice | null } = $props();
    const t = useTranslator();
    const options = $derived(component.options ?? (component.boolean ? booleanOptions(t) : []));

    function choose(next: string | null) {
        onChange(next === null ? null : component.boolean ? next === 'true' : next);
    }
</script>

{#snippet choices()}
    {#each options as option, index (option.value)}
        <RadioOption
            id={`${id}-${index}`}
            {option}
            description={component.descriptions?.[option.value]}
            card={component.cards ? { icon: component.icons?.[option.value], inline: component.inline } : undefined}
            unavailable={component.disabledOptions?.includes(option.value) ?? false}
            {disabled}
            invalid={!!error}
        />
    {/each}
{/snippet}

<FieldSet data-invalid={!!error}>
    <FieldHeading {id} {component} legendId={`${id}-legend`} />
    <RadioGroup
        {id}
        name={component.name}
        required={component.required}
        {disabled}
        bind:value={() => toKey(value), (next) => choose(next ?? null)}
        aria-labelledby={`${id}-legend`}
        aria-invalid={!!error}
        aria-describedby={ariaDescribedBy}
        class={cn(
            component.cards && 'gap-3',
            component.inline && ['flex flex-wrap', !component.cards && 'gap-x-6 gap-y-3'],
            // Without options it takes no gap above the text that says why.
            options.length === 0 && 'absolute',
        )}
        onfocusout={onBlur}
    >
        {#if component.columns && !component.inline}
            <ChoiceGrid columns={gridColumns(component.columns)} direction={component.gridDirection} class="gap-3">
                {@render choices()}
            </ChoiceGrid>
        {:else}
            {@render choices()}
        {/if}
    </RadioGroup>
    {#if notice}<FieldDescription role={notice.role}>{notice.text}</FieldDescription>{/if}
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</FieldSet>
