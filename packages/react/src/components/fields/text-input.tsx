import {
    errorId,
    fieldWidth,
    formatMoney,
    formatPattern,
    parseMoney,
    textValue,
    type FieldProps,
    type TextInput,
} from '@halogenhq/core';
import { currencyAffix, numberInputText, readNumber } from '@halogenhq/core/number-input';
import type { FormDataConvertible } from '@inertiajs/core';
import { stepBy, stepFromKey } from '@ui-sdk/core/number';
import { PasswordInput, PasswordInputControl, PasswordInputToggle } from '@ui-sdk/react/password-input';
import { CopyIcon, EyeIcon, EyeOffIcon } from 'lucide-react';
import { useState, type ChangeEvent, type KeyboardEvent, type ReactNode } from 'react';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { AffixActions, useHasAffixActions } from '@/components/fields/form-actions';
import { controlState, groupControlState } from '@/components/fields/control-state';
import { Icon } from '@/components/icon';
import { Field, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import {
    InputGroup,
    InputGroupAddon,
    InputGroupButton,
    InputGroupInput,
    InputGroupText,
} from '@/components/ui/input-group';
import { copyText } from '@/lib/clipboard';
import { cn } from '@/lib/cn';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

// A text prefix or suffix sits on a muted add-on of its own, apart from what the user types, with a divider in the
// frame's colour, which a disabled field quiets.
const MUTED_PREFIX = 'self-stretch rounded-s-inherit border-e border-input bg-inset pe-2.5';
const MUTED_SUFFIX = 'self-stretch rounded-e-inherit border-s border-input bg-inset ps-2.5';

/**
 * A single-line input of text, a number or a password. A number input reads what is typed in the page's formatting
 * locale, with its decimal and grouping separators, as "1,5" in Vietnamese, and writes a JSON number, `null` when it
 * is empty, or the text as typed when the locale can't read it, which the server refuses as a field error; it keeps the
 * text as typed until a value that it didn't write replaces it, and as a spinbutton its Up and Down keys step it by the
 * field's step, or by 1, within its bounds.
 * An amount of money also shows its currency's symbol where the locale writes it, and groups the amount at the
 * currency's decimal places once the input loses focus, as a money mask groups it with its own separators whatever the
 * locale; a pattern mask types its fixed characters for the user. A
 * password always starts empty, since the record never sends it, and with `revealable` it is UI SDK's Password Input,
 * whose toggle shows and hides what the user typed, keeps the caret, and hides it again as its form submits. The
 * prefix, its icon and the prefix actions show before the input, and the suffix's icon, the suffix, the copy button and
 * the suffix actions after it, the prefix and the suffix as muted add-ons.
 */
export function TextInputField(props: FieldProps<TextInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, placeholder, maxLength, minLength, pattern, inputMode } = component;
    const { prefix, suffix, prefixIcon, suffixIcon, minValue, maxValue, step, readOnly } = component;
    const { prefixActions, suffixActions, mask, datalist, copyable, currency } = component;
    const money = mask && 'money' in mask ? mask.money : undefined;
    const shape = mask && 'pattern' in mask ? mask.pattern : undefined;
    const isNumber = component.type === 'number' || !!currency;
    // A number in the page's locale is a spinbutton on a text input, as WAI-ARIA's pattern has it; a money mask's
    // fixed separators keep a plain text box.
    const spins = isNumber && !money;
    const isPassword = component.type === 'password';
    const revealable = isPassword && !!component.revealable;
    const t = useTranslator();
    const locale = useFormattingLocale();
    const read = (text: string) => (money ? parseMoney(text, money) : readNumber(text, locale, currency));
    const show = (written: FormDataConvertible) =>
        money ? formatMoney(written, money) : numberInputText(written, locale, currency);
    const [numberText, setNumberText] = useNumberText(value, show);
    const symbol = currency ? currencyAffix(locale, currency) : undefined;
    const prefixText = symbol?.side === 'start' ? symbol.symbol : prefix;
    const suffixText = symbol?.side === 'end' ? symbol.symbol : suffix;
    const hasActions = useHasAffixActions(prefixActions, suffixActions);
    const listId = datalist?.length ? `${id}-suggestions` : undefined;
    const box = cn('h-control', controlState({ readOnly, disabled }), fieldWidth(component));

    const input = {
        id,
        name,
        type: isNumber ? 'text' : (component.type ?? 'text'),
        required,
        disabled,
        readOnly: readOnly ?? undefined,
        placeholder: placeholder ?? undefined,
        maxLength: maxLength ?? undefined,
        minLength: minLength ?? undefined,
        pattern: pattern ?? undefined,
        inputMode: money
            ? money.precision > 0
                ? 'decimal'
                : 'numeric'
            : (inputMode ?? (isNumber ? 'decimal' : undefined)),
        list: listId,
        role: spins ? 'spinbutton' : undefined,
        'aria-valuenow': spins && typeof value === 'number' ? value : undefined,
        'aria-valuemin': spins ? (minValue ?? undefined) : undefined,
        'aria-valuemax': spins ? (maxValue ?? undefined) : undefined,
        autoCapitalize: component.autocapitalize ?? undefined,
        value: isNumber ? numberText : isPassword ? (typeof value === 'string' ? value : '') : textOf(value),
        onChange: (event: ChangeEvent<HTMLInputElement>) => {
            const text = event.target.value;
            if (!isNumber) return onChange(textValue(component, shape ? formatPattern(text, shape) : text));
            const next = read(text);
            setNumberText(text, next);
            onChange(next);
        },
        onKeyDown: (event: KeyboardEvent<HTMLInputElement>) => {
            // Up and Down step the number, while Left, Right, Home and End stay the caret's.
            const move = spins && !readOnly ? stepFromKey(event, { arrows: 'vertical' }) : null;
            if (!move?.direction) return;
            event.preventDefault();
            const range = { min: minValue ?? -Infinity, max: maxValue ?? Infinity, step: step ?? 1 };
            const next = stepBy(typeof value === 'number' ? value : (minValue ?? 0), move, range);
            setNumberText(show(next), next);
            onChange(next);
        },
        onBlur: () => {
            if (money || currency) setNumberText(show(value), value);
            onBlur?.();
        },
        autoComplete: component.autocomplete ?? (isPassword ? 'new-password' : undefined),
        'aria-invalid': !!error,
        'aria-describedby': ariaDescribedBy,
    };
    const copy = copyable && !isPassword && (
        <InputGroupButton
            size="icon-xs"
            aria-label={t('table.copy', { label: component.label })}
            disabled={value == null || value === ''}
            onClick={() => copyText(textOf(value), t)}
        >
            <CopyIcon />
        </InputGroupButton>
    );

    // A revealable password is Password Input's: it holds the value and the field's state, and sets the input's type.
    const { type: _type, value: text, onChange: _change, name: _name, required: _required, ...control } = input;
    const group = (children: ReactNode) =>
        revealable ? (
            <PasswordInput
                value={text}
                onValueChange={(next) => onChange(textValue(component, next))}
                name={name}
                required={required}
                disabled={disabled}
                readOnly={readOnly ?? undefined}
                autoComplete={input.autoComplete}
                render={<InputGroup aria-disabled={disabled || undefined} className={box} />}
            >
                <PasswordInputControl
                    render={<InputGroupInput {...control} className={groupControlState({ disabled })} />}
                />
                {children}
            </PasswordInput>
        ) : (
            // A disabled group is inactive as a whole, its prefix and suffix included.
            <InputGroup aria-disabled={disabled || undefined} className={box}>
                <InputGroupInput {...input} className={groupControlState({ disabled })} />
                {children}
            </InputGroup>
        );

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            {prefixText || suffixText || prefixIcon || suffixIcon || revealable || copy || hasActions ? (
                group(
                    <>
                        {(prefixText || prefixIcon) && (
                            <InputGroupAddon
                                align="inline-start"
                                className={cn(prefixText && [MUTED_PREFIX, disabled && 'border-border'])}
                            >
                                {prefixText && <InputGroupText>{prefixText}</InputGroupText>}
                                {prefixIcon && <Icon name={prefixIcon} aria-hidden="true" />}
                            </InputGroupAddon>
                        )}
                        <AffixActions actions={prefixActions} align="inline-start" />
                        {(suffixText || suffixIcon || revealable || copy) && (
                            <InputGroupAddon
                                align="inline-end"
                                className={cn(suffixText && [MUTED_SUFFIX, disabled && 'border-border'])}
                            >
                                {suffixIcon && <Icon name={suffixIcon} aria-hidden="true" />}
                                {suffixText && <InputGroupText>{suffixText}</InputGroupText>}
                                {copy}
                                {revealable && (
                                    <PasswordInputToggle
                                        aria-label={t('forms.fields.password.show')}
                                        render={<InputGroupButton size="icon-xs" />}
                                    >
                                        {(state) => (state.visible ? <EyeOffIcon /> : <EyeIcon />)}
                                    </PasswordInputToggle>
                                )}
                            </InputGroupAddon>
                        )}
                        <AffixActions actions={suffixActions} align="inline-end" />
                    </>,
                )
            ) : (
                <Input {...input} className={box} />
            )}
            {listId && (
                <datalist id={listId}>
                    {datalist?.map((suggestion) => (
                        <option key={suggestion} value={suggestion} />
                    ))}
                </datalist>
            )}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

function textOf(value: FormDataConvertible) {
    return value == null ? '' : String(value);
}

/**
 * The text a number input shows: as the user typed it, until a value that the input didn't write, such as a reset
 * one, replaces it, which shows as `shownOf` writes it.
 */
function useNumberText(value: FormDataConvertible, shownOf: (written: FormDataConvertible) => string) {
    const [text, setText] = useState(() => shownOf(value));
    const [shown, setShown] = useState(value);
    if (shown !== value) {
        setShown(value);
        setText(shownOf(value));
    }
    const write = (next: string, written: FormDataConvertible) => {
        setText(next);
        setShown(written);
    };
    return [text, write] as const;
}
