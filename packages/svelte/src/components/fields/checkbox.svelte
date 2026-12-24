<script lang="ts">
    import { errorId, type Checkbox, type FieldProps } from '@halogenhq/core';
    import { hasHelperText, hasHint } from '@halogenhq/core/form-control';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { Checkbox as CheckboxControl } from '@/components/ui/checkbox';
    import { Field, FieldContent, FieldError } from '@/components/ui/field';
    import { cn } from '@/lib/cn';

    // Only an `accepted` checkbox is required in the browser: a required one may still be left unchecked, since `false`
    // is a value.
    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<Checkbox> = $props();
</script>

<Field
    orientation="horizontal"
    class={cn(!hasHelperText(component) && !hasHint(component) && !error && 'choice-row')}
    data-invalid={!!error}
    data-disabled={disabled || undefined}
>
    <CheckboxControl
        {id}
        name={component.name}
        bind:checked={() => value === true, (on) => onChange(on === true)}
        required={component.accepted}
        {disabled}
        aria-invalid={!!error}
        aria-describedby={ariaDescribedBy}
        onblur={onBlur}
    />
    <FieldContent>
        <FieldHeading {id} {component} />
        <FieldHelperText {id} {component} {value} />
        {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
    </FieldContent>
</Field>
