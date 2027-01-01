<script lang="ts">
    import { errorId, fieldWidth, formatPattern, textValue, type FieldProps, type TextInput } from '@halogenhq/core';
    import {
        amountInputMode,
        amountOf,
        currencyAffix,
        isNumberInput,
        numberInputText,
        readNumber,
        stepOf,
    } from '@halogenhq/core/number-input';
    import type { FormDataConvertible } from '@inertiajs/core';
    import { stepBy, stepFromKey } from '@ui-sdk/core/number';
    import { FieldHeading, FieldHelperText, useLabelInside } from '@/components/fields/field-label';
    import { useHasAffixActions } from '@/components/fields/form-actions';
    import { Field, FieldError } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { InputGroup, InputGroupInput } from '@/components/ui/input-group';
    import { useFormattingLocale } from '@/lib/format';
    import PasswordBox from './password-box.svelte';
    import TextInputAffixes from './text-input-affixes.svelte';
    import { useTypedText } from './use-typed-text.svelte';

    // A number input reads what is typed in the page's formatting locale, as "1,5" in Vietnamese, and writes a JSON
    // number, or the text as typed when the locale can't read it, which the server refuses as a field error. A money
    // mask groups with its own separators whatever the locale. A password always starts empty, since the record never
    // sends it.
    let {
        component,
        value,
        id,
        ariaDescribedBy,
        error,
        disabled,
        onChange,
        onBlur: onLeave,
    }: FieldProps<TextInput> = $props();

    const locale = useFormattingLocale();
    const money = $derived(component.mask && 'money' in component.mask ? component.mask.money : undefined);
    const shape = $derived(component.mask && 'pattern' in component.mask ? component.mask.pattern : undefined);
    const isNumber = $derived(isNumberInput(component));
    // A number in the page's locale is a spinbutton on a text input, as WAI-ARIA's pattern has it; a money mask's fixed
    // separators keep a plain text box.
    const spins = $derived(isNumber && !money);
    const isPassword = $derived(component.type === 'password');
    const symbol = $derived(component.currency ? currencyAffix(locale.current, component.currency) : undefined);
    const copies = $derived(!!component.copyable && !isPassword);
    const offersTags = $derived(!!component.mergeTags?.length);
    const tags = $derived(offersTags && !disabled && !component.readOnly ? component.mergeTags : undefined);
    const listId = $derived(component.datalist?.length ? `${id}-suggestions` : undefined);
    const width = $derived(fieldWidth(component));
    const labelInside = useLabelInside(() => component);
    const hasActions = useHasAffixActions(
        () => component.prefixActions,
        () => component.suffixActions,
    );

    const show = (written: FormDataConvertible) => numberInputText(written, locale.current, component);
    const number = useTypedText(
        () => value,
        show,
        () => component.currency,
    );
    const text = $derived(value == null ? '' : String(amountOf(value, component)));
    const shown = $derived(isNumber ? number.current : isPassword ? (typeof value === 'string' ? value : '') : text);

    const hasBox = $derived(
        labelInside.current ||
            !!(symbol || component.prefix || component.suffix || component.prefixIcon || component.suffixIcon) ||
            copies ||
            offersTags ||
            hasActions.current,
    );

    const control = $derived({
        id,
        type: isNumber ? 'text' : (component.type ?? 'text'),
        disabled,
        readonly: component.readOnly ?? undefined,
        placeholder: component.placeholder ?? undefined,
        maxlength: component.maxLength ?? undefined,
        minlength: component.minLength ?? undefined,
        pattern: component.pattern ?? undefined,
        inputmode: amountInputMode(component) ?? component.inputMode ?? (isNumber ? ('decimal' as const) : undefined),
        list: listId,
        role: spins ? 'spinbutton' : undefined,
        'aria-valuenow': spins && typeof value === 'number' ? amountOf(value, component) : undefined,
        'aria-valuemin': spins ? amountOf(component.minValue, component) : undefined,
        'aria-valuemax': spins ? amountOf(component.maxValue, component) : undefined,
        autocapitalize: component.autocapitalize ?? undefined,
        autocomplete: (component.autocomplete ?? (isPassword ? 'new-password' : undefined)) as 'on' | undefined,
        'aria-invalid': !!error,
        'aria-describedby': ariaDescribedBy,
    });
    const input = $derived({ ...control, name: component.name, required: component.required, onkeydown, onblur });

    function type(typed: string) {
        if (!isNumber) return onChange(textValue(component, shape ? formatPattern(typed, shape) : typed));
        const next = readNumber(typed, locale.current, component);
        number.write(typed, next);
        onChange(next);
    }

    function onkeydown(event: KeyboardEvent) {
        // Up and Down step the number, while Left, Right, Home and End stay the caret's.
        const move = spins && !component.readOnly ? stepFromKey(event, { arrows: 'vertical' }) : null;
        if (!move?.direction) return;
        event.preventDefault();
        const { minValue, maxValue } = component;
        // Text whose digits a number would round, or that isn't one, stays as it is.
        const from = typeof value === 'string' ? readNumber(value) : value;
        if (typeof from === 'string') return;
        const range = { min: minValue ?? -Infinity, max: maxValue ?? Infinity, step: stepOf(component) };
        const next = stepBy(typeof from === 'number' ? from : (minValue ?? 0), move, range);
        number.write(show(next), next);
        onChange(next);
    }

    function onblur() {
        if (money || component.currency) number.write(show(value), value);
        onLeave?.();
    }
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    {#if !labelInside.current}<FieldHeading {id} {component} />{/if}
    {#if isPassword && component.revealable}
        <PasswordBox
            bind:value={() => shown, type}
            name={component.name}
            required={component.required}
            {control}
            class={width}
            onBlur={onblur}
        >
            <TextInputAffixes {id} {component} labelInside={labelInside.current} {symbol} />
        </PasswordBox>
    {:else if hasBox}
        <!-- A disabled group is inactive as a whole, its prefix and suffix included. -->
        <InputGroup aria-disabled={disabled || undefined} class={width}>
            <InputGroupInput {...input} bind:value={() => shown, type} />
            <TextInputAffixes
                {id}
                {component}
                labelInside={labelInside.current}
                {symbol}
                copied={copies ? text : undefined}
                {tags}
            />
        </InputGroup>
    {:else}
        <Input {...input} class={width} bind:value={() => shown, type} />
    {/if}
    {#if listId}
        <datalist id={listId}>
            {#each component.datalist ?? [] as suggestion (suggestion)}<option value={suggestion}></option>{/each}
        </datalist>
    {/if}
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
