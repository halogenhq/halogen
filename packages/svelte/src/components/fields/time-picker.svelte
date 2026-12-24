<script lang="ts">
    import { errorId, type FieldProps, type TimePicker } from '@halogenhq/core';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { Field, FieldError } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import TimeControl from './time-control.svelte';

    // No time zone shifts a time of day. The store keeps the record's own value until the user changes the input, so
    // that saving another field keeps its seconds.
    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<TimePicker> = $props();

    const digits = $derived(component.withoutSeconds ? 5 : 8);
    const time = $derived(typeof value === 'string' && value !== '' ? value : null);
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    {#if component.native}
        <Input
            {id}
            name={component.name}
            type="time"
            step={component.withoutSeconds ? 60 : 1}
            min={component.minTime?.slice(0, digits)}
            max={component.maxTime?.slice(0, digits)}
            bind:value={() => time?.slice(0, digits) ?? '', (next) => onChange(next || null)}
            required={component.required}
            {disabled}
            readonly={component.readOnly ?? undefined}
            aria-invalid={!!error}
            aria-describedby={ariaDescribedBy}
            class="w-fit dark:scheme-dark"
            onblur={onBlur}
        />
    {:else}
        <TimeControl
            {id}
            {component}
            label={component.label}
            value={time}
            describedBy={ariaDescribedBy}
            invalid={!!error}
            {disabled}
            {onChange}
            {onBlur}
        />
    {/if}
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
