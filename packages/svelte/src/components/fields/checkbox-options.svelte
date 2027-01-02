<script lang="ts">
    import { descriptionId, titleId, type CheckboxList, type SelectOption } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';
    import { ChoiceGrid } from '@/components/fields/grid';
    import { Checkbox } from '@/components/ui/checkbox';
    import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
    import ChoiceCard from './choice-card.svelte';

    let {
        component,
        options,
        from,
        id: fieldId,
        checked,
        disabledOptions,
        invalid,
        disabled,
        onCheck,
        onBlur,
        ...props
    }: {
        component: CheckboxList;
        options: SelectOption[];
        // The place of the first option among those that the field shows.
        from: number;
        id: string;
        checked: string[];
        disabledOptions: Set<string>;
        invalid: boolean;
        disabled: boolean;
        onCheck: (value: string, on: boolean) => void;
        onBlur?: () => void;
        role?: 'group';
        'aria-labelledby'?: string;
    } = $props();
    const full = $derived(component.maxItems != null && checked.length >= component.maxItems);
</script>

<ChoiceGrid columns={gridColumns(component.columns ?? {})} direction={component.gridDirection} class="gap-3" {...props}>
    {#each options as option, index (option.value)}
        <!-- The first checkbox has the field's id, which a failed save focuses. -->
        {const id = $derived(from + index === 0 ? fieldId : `${fieldId}-${from + index}`)}
        {const isChecked = $derived(checked.includes(option.value))}
        {const description = $derived(component.descriptions?.[option.value] ?? option.description)}
        {const unavailable = $derived(disabled || disabledOptions.has(option.value) || (full && !isChecked))}
        {#snippet control()}
            <!-- A card has the ring. -->
            <Checkbox
                {id}
                bind:checked={() => isChecked, (on) => onCheck(option.value, on === true)}
                disabled={unavailable}
                aria-invalid={invalid}
                aria-labelledby={component.cards ? titleId(id) : undefined}
                aria-describedby={description ? descriptionId(id) : undefined}
                onblur={onBlur}
                class={component.cards ? 'focus-visible:ring-0' : undefined}
            />
        {/snippet}
        {#if component.cards}
            <ChoiceCard
                {id}
                {option}
                {description}
                icon={component.icons?.[option.value] ?? option.icon}
                {unavailable}
                children={control}
            />
        {:else}
            <Field
                orientation="horizontal"
                class={description ? undefined : 'choice-row'}
                data-disabled={unavailable || undefined}
            >
                {@render control()}
                <FieldContent>
                    <FieldLabel for={id} class="font-normal">{option.label}</FieldLabel>
                    {#if description}<FieldDescription id={descriptionId(id)}>{description}</FieldDescription>{/if}
                </FieldContent>
            </Field>
        {/if}
    {/each}
</ChoiceGrid>
