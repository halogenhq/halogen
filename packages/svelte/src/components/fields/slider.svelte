<script lang="ts">
    import { errorId, type FieldProps, type Slider } from '@halogenhq/core';
    import {
        SliderControl,
        SliderIndicator,
        Slider as SliderRoot,
        SliderThumb,
        SliderTrack,
        SliderValue,
    } from '@ui-sdk/svelte/slider';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { Field, FieldError } from '@/components/ui/field';
    import { useTranslator } from '@/lib/i18n';

    // A nullable column's empty value shows the thumbs at the ends until one moves. It composes UI SDK's slider parts in
    // the registry slider's look, since each thumb's range input needs a name of its own and the label sits above the
    // track.
    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<Slider> = $props();
    const t = useTranslator();

    const shown = $derived.by(() => {
        const { minValue, maxValue, range } = component;
        if (range) return Array.isArray(value) && value.length === 2 ? value.map(Number) : [minValue, maxValue];
        return typeof value === 'number' ? value : minValue;
    });
    const thumbs = $derived.by(() => {
        const { label, range } = component;
        return range ? [t('forms.fields.slider.low', { label }), t('forms.fields.slider.high', { label })] : [label];
    });
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <SliderRoot
        {id}
        bind:value={() => shown, (next) => next !== undefined && onChange(next)}
        min={component.minValue}
        max={component.maxValue}
        step={component.step ?? undefined}
        required={component.required}
        {disabled}
        readOnly={component.readOnly ?? undefined}
        thumbAlignment="edge"
        class="flex w-full flex-col gap-3"
        onValueCommit={onBlur}
    >
        <div class="flex items-center justify-between gap-2">
            <FieldHeading {id} {component} />
            <SliderValue class="text-sm text-muted-foreground tabular-nums" />
        </div>
        <SliderControl class="relative flex w-full touch-none items-center py-2 select-none data-disabled:opacity-50">
            <SliderTrack class="relative h-1 w-full grow overflow-hidden rounded-full bg-muted select-none">
                <SliderIndicator class="h-full bg-primary select-none" />
            </SliderTrack>
            {#each thumbs as name, index (index)}
                <SliderThumb
                    {index}
                    aria-label={name}
                    aria-describedby={ariaDescribedBy}
                    data-invalid={error ? '' : undefined}
                    class="relative block size-3 shrink-0 rounded-full border border-ring bg-white ring-ring/50 transition-[color,box-shadow] select-none after:absolute after:-inset-2 hover:ring-3 focus-visible:ring-3 focus-visible:outline-hidden active:ring-3 data-disabled:pointer-events-none data-invalid:border-destructive data-invalid:focus-visible:ring-ring pointer-coarse:after:-inset-4"
                />
            {/each}
        </SliderControl>
    </SliderRoot>
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
