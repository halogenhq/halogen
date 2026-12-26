<script lang="ts">
    import {
        errorId,
        fieldOptions,
        type CustomField,
        type CustomFieldProps,
        type FieldSnapshot,
    } from '@halogenhq/core';
    import { controlProps } from '@halogenhq/core/form-control';
    import { fieldUpload } from '@halogenhq/core/upload';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { ControlPlaceholder } from '@/components/form/field-placeholder';
    import HostComponent from '@/components/host-component.svelte';
    import { Field, FieldError } from '@/components/ui/field';
    import { usePanel } from '@/lib/panel-context.svelte';
    import type { FormContext } from './context';

    // A host's control has no read-only state of its own, so a read-only field shows it disabled.
    let { component, field, context }: { component: CustomField; field: FieldSnapshot; context: FormContext } =
        $props();
    const panel = usePanel();
    const path = $derived((context.fieldPath ?? '') + component.name);
    const options = $derived(fieldOptions(context.optionsUrl, path, context.recordKey));
    const upload = $derived(
        fieldUpload({
            panelPath: panel.current.path,
            target: context.files?.target,
            field: path,
            track: context.store.trackUpload,
        }),
    );
    const control = $derived.by((): CustomFieldProps => {
        const { id, ariaDescribedBy, ...props } = controlProps(component, field, context, true);
        return {
            component,
            props: component.props,
            ...props,
            controlId: id,
            describedBy: ariaDescribedBy,
            options,
            upload,
        };
    });
</script>

<Field data-invalid={!!control.error}>
    <FieldHeading id={control.controlId} {component} />
    <HostComponent name={component.component} props={control}>
        {#snippet fallback()}<ControlPlaceholder />{/snippet}
    </HostComponent>
    <FieldHelperText id={control.controlId} {component} value={control.value} />
    {#if control.error}<FieldError id={errorId(control.controlId)}>{control.error}</FieldError>{/if}
</Field>
