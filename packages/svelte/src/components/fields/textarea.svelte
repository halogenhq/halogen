<script module lang="ts">
    const GRAMMARLY_OFF = { 'data-gramm': 'false', 'data-gramm_editor': 'false', 'data-enable-grammarly': 'false' };
</script>

<script lang="ts">
    import { errorId, textValue, type FieldProps, type Textarea } from '@halogenhq/core';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { Field, FieldError } from '@/components/ui/field';
    import { Textarea as TextareaControl } from '@/components/ui/textarea';
    import { cn } from '@/lib/cn';

    // `withoutGrammarly` asks Grammarly's extension, by the attributes that it reads, to leave the field alone.
    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<Textarea> = $props();

    const rows = $derived(component.rows ?? 4);
    // `min-h` keeps the rows while the content sizes the field; a fixed field sizes by `rows`. A field stretches its
    // control over its column, whatever its `cols`.
    const style = $derived(
        [
            component.autosize && `min-height: calc(${rows}lh + 1rem + 2px)`,
            component.cols && `width: calc(${component.cols}ch + 1.25rem + 2px)`,
        ]
            .filter(Boolean)
            .join('; ') || undefined,
    );
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    <TextareaControl
        {id}
        {...component.withoutGrammarly ? GRAMMARLY_OFF : {}}
        name={component.name}
        required={component.required}
        {disabled}
        readonly={component.readOnly ?? undefined}
        placeholder={component.placeholder ?? undefined}
        maxlength={component.maxLength ?? undefined}
        minlength={component.minLength ?? undefined}
        {rows}
        cols={component.cols ?? undefined}
        bind:value={() => (value == null ? '' : String(value)), (text) => onChange(textValue(component, text ?? ''))}
        aria-invalid={!!error}
        aria-describedby={ariaDescribedBy}
        {style}
        class={cn(
            component.autosize ? 'field-sizing-content' : 'min-h-0 field-sizing-fixed',
            component.cols && 'max-w-full',
        )}
        onblur={onBlur}
    />
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
