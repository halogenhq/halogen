<script lang="ts">
    import { descriptionId, titleId, type Icon, type SelectOption } from '@halogenhq/core';
    import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
    import { RadioGroupItem } from '@/components/ui/radio-group';
    import { cn } from '@/lib/cn';
    import ChoiceCard from './choice-card.svelte';

    let {
        id,
        option,
        description,
        card,
        unavailable,
        disabled,
        invalid,
    }: {
        id: string;
        option: SelectOption;
        description?: string;
        card?: { icon?: Icon; inline?: boolean };
        // Off by itself, where `disabled` turns off the whole group.
        unavailable: boolean;
        disabled: boolean;
        invalid: boolean;
    } = $props();
</script>

{#snippet control()}
    <!-- A card has the ring. -->
    <RadioGroupItem
        {id}
        value={option.value}
        disabled={unavailable || undefined}
        aria-invalid={invalid}
        aria-labelledby={card ? titleId(id) : undefined}
        aria-describedby={description ? descriptionId(id) : undefined}
        class={cn(card && 'focus-visible:ring-0')}
    />
{/snippet}

{#if card}
    <ChoiceCard
        {id}
        {option}
        {description}
        icon={card.icon}
        unavailable={disabled || unavailable}
        class={cn(card.inline && 'has-[>[data-slot=field]]:w-auto')}
        children={control}
    />
{:else}
    <!-- The field's data-disabled dims the option's label with its radio. -->
    <Field
        orientation="horizontal"
        class={cn('w-auto', !description && 'choice-row')}
        data-disabled={disabled || unavailable || undefined}
    >
        {@render control()}
        <FieldContent>
            <FieldLabel for={id} class="font-normal">{option.label}</FieldLabel>
            {#if description}<FieldDescription id={descriptionId(id)}>{description}</FieldDescription>{/if}
        </FieldContent>
    </Field>
{/if}
