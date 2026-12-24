<script module lang="ts">
    import type { ColorFormat } from '@halogenhq/core';

    // As the server's rule for a hex color checks it.
    const HEX = '#(?:[0-9a-fA-F]{3,4}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})';

    // The space whose channels the picker edits for each format, which writes the value in that format.
    const SPACES = { hex: 'hsv', rgb: 'srgb', hsl: 'hsl', oklch: 'oklch' } as const satisfies Record<
        ColorFormat,
        string
    >;

    // The color that the picker's parts start from while the input holds none.
    const START = { hex: '#808080', rgb: 'rgb(128 128 128)', hsl: 'hsl(0 0% 50%)', oklch: 'oklch(0.6 0 0)' };

    const THUMB = 'size-4 rounded-full border-2 border-white bg-(--color-picker-color) shadow-sm';
</script>

<script lang="ts">
    import { errorId, type ColorPicker, type FieldProps } from '@halogenhq/core';
    import SlashIcon from '@lucide/svelte/icons/slash';
    import XIcon from '@lucide/svelte/icons/x';
    import { parseColor } from '@ui-sdk/svelte/color';
    import {
        ColorPickerArea,
        ColorPickerAreaCanvas,
        ColorPickerAreaThumb,
        ColorPicker as ColorPickerRoot,
        ColorPickerSlider,
        ColorPickerSliderThumb,
        ColorPickerSwatch,
        ColorPickerSwatches,
        ColorPickerSwatchItem,
    } from '@ui-sdk/svelte/color-picker';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { useComboboxAnchor } from '@/components/ui/combobox';
    import { Field, FieldError } from '@/components/ui/field';
    import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from '@/components/ui/input-group';
    import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
    import { useTranslator } from '@/lib/i18n';

    // The input is the field's own, beside UI SDK's color picker, so that it may stay empty.
    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<ColorPicker> =
        $props();
    const t = useTranslator();

    const format = $derived(component.format ?? 'hex');
    const text = $derived(typeof value === 'string' ? value : '');
    const color = $derived(parseColor(text) ? text : null);
    const write = (next: string | undefined) => onChange(component.nullable && !next ? null : (next ?? ''));
    // The picker opens under the whole field, not under the swatch inside it.
    const group = useComboboxAnchor();
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    <InputGroup {...group.props} aria-disabled={disabled || undefined}>
        <InputGroupAddon align="inline-start">
            <ColorPickerRoot
                bind:value={() => color ?? START[format], write}
                space={SPACES[format]}
                {disabled}
                readOnly={component.readOnly ?? undefined}
                aria-label={component.label}
            >
                <Popover>
                    <!-- 24px, the smallest target WCAG 2.2 allows (2.5.8). -->
                    <PopoverTrigger
                        aria-label={t('forms.fields.color.pick')}
                        aria-controls={id}
                        {disabled}
                        class="relative size-6 shrink-0 cursor-pointer overflow-hidden rounded-sm border border-border disabled:cursor-not-allowed"
                    >
                        {#if color}
                            <ColorPickerSwatch class="absolute inset-0 bg-(--color-picker-color)" />
                        {:else}
                            <span aria-hidden="true" title={t('forms.fields.color.empty')} class="absolute inset-0">
                                <SlashIcon class="size-full text-destructive" />
                            </span>
                        {/if}
                    </PopoverTrigger>
                    <PopoverContent anchor={group.current ?? undefined} align="start" class="w-64">
                        <ColorPickerArea
                            aria-label={t('forms.fields.color.area', { label: component.label })}
                            class="relative h-36 w-full rounded-md bg-(image:--color-area-background)"
                        >
                            {#if format === 'oklch'}<ColorPickerAreaCanvas class="absolute inset-0" />{/if}
                            <ColorPickerAreaThumb class={THUMB} />
                        </ColorPickerArea>
                        <ColorPickerSlider
                            channel="hue"
                            aria-label={t('forms.fields.color.hue')}
                            class="relative h-3 w-full rounded-full bg-(image:--color-slider-background)"
                        >
                            <ColorPickerSliderThumb class={THUMB} />
                        </ColorPickerSlider>
                        {#if component.alpha}
                            <ColorPickerSlider
                                channel="alpha"
                                aria-label={t('forms.fields.color.alpha')}
                                class="relative h-3 w-full rounded-full alpha-track"
                            >
                                <ColorPickerSliderThumb class={THUMB} />
                            </ColorPickerSlider>
                        {/if}
                        {#if component.swatches?.length}
                            <ColorPickerSwatches
                                aria-label={t('forms.fields.color.swatches')}
                                class="flex flex-wrap gap-1.5"
                            >
                                {#each component.swatches as swatch (swatch)}
                                    <ColorPickerSwatchItem
                                        value={swatch}
                                        class="size-6 cursor-pointer rounded-sm border border-border bg-(--color-picker-color) data-[selected]:ring-2 data-[selected]:ring-ring"
                                    />
                                {/each}
                            </ColorPickerSwatches>
                        {/if}
                    </PopoverContent>
                </Popover>
            </ColorPickerRoot>
        </InputGroupAddon>
        <InputGroupInput
            {id}
            name={component.name}
            bind:value={() => text, write}
            required={component.required}
            {disabled}
            readonly={component.readOnly ?? undefined}
            placeholder={component.placeholder ?? START[format]}
            pattern={format === 'hex' ? HEX : undefined}
            spellcheck={false}
            autocomplete="off"
            class="font-mono"
            aria-invalid={!!error}
            aria-describedby={ariaDescribedBy}
            onblur={onBlur}
        />
        {#if component.nullable && text !== '' && !component.readOnly}
            <InputGroupAddon align="inline-end">
                <InputGroupButton
                    size="icon-xs"
                    aria-label={t('forms.fields.color.clear')}
                    aria-controls={id}
                    {disabled}
                    onclick={() => write('')}
                >
                    <XIcon />
                </InputGroupButton>
            </InputGroupAddon>
        {/if}
    </InputGroup>
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
