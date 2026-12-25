<script lang="ts">
    import { errorId, type FieldBase } from '@halogenhq/core';
    import type { FormDataConvertible } from '@inertiajs/core';
    import type { Snippet } from 'svelte';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { Field, FieldError, FieldSet } from '@/components/ui/field';

    // What a field draws around a control whose code loads on its own, so that its words and its error keep their place
    // as the control arrives. `labelInside` says that the control draws the label in its box, and `group` that a legend
    // names the control under the id `<id>-legend`.
    let {
        component,
        id,
        value,
        error,
        disabled,
        labelInside,
        group,
        children,
    }: {
        component: FieldBase;
        id: string;
        value: FormDataConvertible;
        error?: string;
        disabled?: boolean;
        labelInside?: boolean;
        group?: boolean;
        children: Snippet;
    } = $props();
</script>

{#snippet content()}
    {#if !labelInside}<FieldHeading {id} {component} legendId={group ? `${id}-legend` : undefined} />{/if}
    {@render children()}
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
{/snippet}

{#if group}
    <!-- A fieldset is at least as wide as its content, so without `min-w-0` a joined row of buttons would widen the
    field past its column rather than part. -->
    <FieldSet data-invalid={!!error} class="min-w-0">{@render content()}</FieldSet>
{:else}
    <Field data-invalid={!!error} data-disabled={disabled || undefined}>{@render content()}</Field>
{/if}
