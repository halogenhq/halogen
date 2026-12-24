<script lang="ts">
    import { errorId, textValue, type FieldProps, type PhoneInput } from '@halogenhq/core';
    import { formatPhone, movePhone, readPhone } from '@halogenhq/core/phone';
    import type { FormDataConvertible } from '@inertiajs/core';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { useComboboxAnchor } from '@/components/ui/combobox';
    import { Field, FieldError } from '@/components/ui/field';
    import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
    import PhoneCountry from './phone-country.svelte';
    import { useTypedText } from './use-typed-text.svelte';

    // The input keeps what the user types as it is, so that the caret never jumps, and groups the digits once they leave
    // it.
    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<PhoneInput> = $props();

    const group = useComboboxAnchor();
    // What the user typed and chose.
    const phone = useTypedText(() => value, show);
    const country = $derived(phone.current.country);

    function show(stored: FormDataConvertible): { text: string; country: string | null } {
        const number = typeof stored === 'string' ? stored : '';
        const { country } = readPhone(number, component.defaultCountry ?? null);
        return { text: formatPhone(number, component.format, country) ?? number, country };
    }

    function type(next: string) {
        const read = readPhone(next, country);
        const written = textValue(component, read.value);
        phone.write({ text: next, country: read.country }, written);
        onChange(written);
    }

    function settle() {
        const grouped = formatPhone(phone.current.text, component.format, country);
        if (grouped) phone.write({ text: grouped, country }, value);
        onBlur?.();
    }

    function move(next: string) {
        const moved = movePhone(phone.current.text, next);
        const { value: number } = readPhone(moved, next);
        const written = textValue(component, number);
        phone.write({ text: formatPhone(number, component.format, next) ?? moved, country: next }, written);
        onChange(written);
    }
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    <InputGroup {...group.props} aria-disabled={disabled || undefined}>
        <InputGroupAddon align="inline-start">
            <PhoneCountry
                countries={component.countries}
                {country}
                withCallingCode={component.format === 'national'}
                locked={disabled || !!component.readOnly}
                anchor={group.current}
                onChange={move}
            />
        </InputGroupAddon>
        <InputGroupInput
            {id}
            name={component.name}
            type="tel"
            dir="ltr"
            bind:value={() => phone.current.text, type}
            required={component.required}
            {disabled}
            readonly={component.readOnly ?? undefined}
            placeholder={component.placeholder ?? undefined}
            autocomplete={(component.autocomplete ?? 'tel') as 'tel'}
            class="tabular-nums rtl:text-end"
            aria-invalid={!!error}
            aria-describedby={ariaDescribedBy}
            onblur={settle}
        />
    </InputGroup>
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
