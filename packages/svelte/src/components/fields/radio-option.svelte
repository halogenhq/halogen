<script lang="ts">
    import { descriptionId, type SelectOption } from '@halogenhq/core';
    import { Field, FieldContent, FieldDescription, FieldLabel } from '@/components/ui/field';
    import { RadioGroupItem } from '@/components/ui/radio-group';
    import { cn } from '@/lib/cn';

    let {
        id,
        option,
        description,
        unavailable,
        disabled,
        invalid,
    }: {
        id: string;
        option: SelectOption;
        description?: string;
        // Off by itself, where `disabled` turns off the whole group.
        unavailable: boolean;
        disabled: boolean;
        invalid: boolean;
    } = $props();
</script>

<!-- The field's data-disabled dims the option's label with its radio. -->
<Field
    orientation="horizontal"
    class={cn('w-auto', !description && 'choice-row')}
    data-disabled={disabled || unavailable || undefined}
>
    <RadioGroupItem
        {id}
        value={option.value}
        disabled={unavailable || undefined}
        aria-invalid={invalid}
        aria-describedby={description ? descriptionId(id) : undefined}
    />
    <FieldContent>
        <FieldLabel for={id} class="font-normal">{option.label}</FieldLabel>
        {#if description}<FieldDescription id={descriptionId(id)}>{description}</FieldDescription>{/if}
    </FieldContent>
</Field>
