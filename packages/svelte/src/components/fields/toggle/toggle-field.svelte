<script lang="ts">
    import { errorId, type FieldProps, type Toggle } from '@halogenhq/core';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { Field, FieldContent, FieldError } from '@/components/ui/field';
    import ToggleSwitch from './toggle-switch.svelte';

    // A switch with its label beside it, or above it when `inline` is `false`.
    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<Toggle> = $props();
    const inline = $derived(component.inline ?? true);
</script>

{#snippet control()}
    <ToggleSwitch
        {id}
        name={component.name}
        bind:checked={() => value === true, onChange}
        required={component.accepted}
        {disabled}
        onIcon={component.onIcon}
        offIcon={component.offIcon}
        onColor={component.onColor}
        offColor={component.offColor}
        aria-invalid={!!error}
        aria-describedby={ariaDescribedBy}
        onblur={onBlur}
    />
{/snippet}

{#snippet under()}
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
{/snippet}

<Field orientation={inline ? 'horizontal' : 'vertical'} data-invalid={!!error} data-disabled={disabled || undefined}>
    {#if inline}
        {@render control()}
        <FieldContent>
            <FieldHeading {id} {component} />
            {@render under()}
        </FieldContent>
    {:else}
        <FieldHeading {id} {component} />
        {@render control()}
        {@render under()}
    {/if}
</Field>
