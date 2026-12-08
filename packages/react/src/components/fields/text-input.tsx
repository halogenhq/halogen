import {
    errorId,
    formatMoney,
    formatPattern,
    numberValue,
    parseMoney,
    textValue,
    type FieldProps,
    type MoneyMask,
    type TextInput,
} from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { CopyIcon, EyeIcon, EyeOffIcon } from 'lucide-react';
import { useState, type ChangeEvent } from 'react';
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
import { useTranslator } from '@/lib/i18n';
import { cn } from 'cn';

/** A text prefix or suffix sits on a muted add-on of its own, apart from what the user types. */
const MUTED_PREFIX = 'self-stretch rounded-s-[inherit] border-e border-input bg-inset pe-2.5';
const MUTED_SUFFIX = 'self-stretch rounded-e-[inherit] border-s border-input bg-inset ps-2.5';

/**
 * A single-line input of text, a number or a password. A number input writes a JSON number, or `null` when it is
 * empty, and keeps the text as typed, such as `1.50`; an integer steps by 1 unless the field sets a step, and a
 * decimal takes any value without one. A money mask groups the number's thousands once the input loses focus and
 * still writes the number; a pattern mask types its fixed characters for the user. A password always starts empty,
 * since the record never sends it, and with `revealable` a button shows and hides what the user typed. The prefix,
 * its icon and the prefix actions show before the input, and the suffix's icon, the suffix, the copy button and the
 * suffix actions after it, the prefix and the suffix as muted add-ons.
 */
export function TextInputField(props: FieldProps<TextInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, placeholder, maxLength, minLength, pattern, inputMode } = component;
    const { prefix, suffix, prefixIcon, suffixIcon, minValue, maxValue, step, readOnly } = component;
    const { prefixActions, suffixActions, mask, datalist, copyable } = component;
    const money = mask && 'money' in mask ? mask.money : undefined;
    const shape = mask && 'pattern' in mask ? mask.pattern : undefined;
    const isNumber = component.type === 'number' && !money;
    const isPassword = component.type === 'password';
    const revealable = isPassword && !!component.revealable;
    const [revealed, setRevealed] = useState(false);
    const t = useTranslator();
    const [numberText, setNumberText] = useNumberText(value, money);
    const hasActions = useHasAffixActions(prefixActions, suffixActions);
    const listId = datalist?.length ? `${id}-suggestions` : undefined;

    const input = {
        id,
        name,
        type: isPassword && revealed ? 'text' : money ? 'text' : (component.type ?? 'text'),
        required,
        disabled,
        readOnly: readOnly ?? undefined,
        placeholder: placeholder ?? undefined,
        maxLength: maxLength ?? undefined,
        minLength: minLength ?? undefined,
        pattern: pattern ?? undefined,
        inputMode: money ? (money.precision > 0 ? 'decimal' : 'numeric') : (inputMode ?? undefined),
        min: minValue,
        max: maxValue,
        step: isNumber ? (step ?? (inputMode === 'numeric' ? 1 : 'any')) : undefined,
        list: listId,
        autoCapitalize: component.autocapitalize ?? undefined,
        value: isNumber || money ? numberText : isPassword ? (typeof value === 'string' ? value : '') : textOf(value),
        onChange: (event: ChangeEvent<HTMLInputElement>) => {
            const text = event.target.value;
            if (money) {
                const next = parseMoney(text, money);
                setNumberText(text, next);
                return onChange(next);
            }
            if (!isNumber) return onChange(textValue(component, shape ? formatPattern(text, shape) : text));
            const next = numberValue(text);
            setNumberText(text, next);
            onChange(next);
        },
        onBlur: () => {
            if (money) setNumberText(formatMoney(value, money), value);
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

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            {prefix || suffix || prefixIcon || suffixIcon || revealable || copy || hasActions ? (
                // A disabled group is inactive as a whole, its prefix and suffix included.
                <InputGroup aria-disabled={disabled || undefined} className={controlState({ readOnly, disabled })}>
                    <InputGroupInput {...input} className={groupControlState({ disabled })} />
                    {(prefix || prefixIcon) && (
                        <InputGroupAddon align="inline-start" className={cn(prefix && MUTED_PREFIX)}>
                            {prefix && <InputGroupText>{prefix}</InputGroupText>}
                            {prefixIcon && <Icon name={prefixIcon} aria-hidden="true" />}
                        </InputGroupAddon>
                    )}
                    <AffixActions actions={prefixActions} align="inline-start" />
                    {(suffix || suffixIcon || revealable || copy) && (
                        <InputGroupAddon align="inline-end" className={cn(suffix && MUTED_SUFFIX)}>
                            {suffixIcon && <Icon name={suffixIcon} aria-hidden="true" />}
                            {suffix && <InputGroupText>{suffix}</InputGroupText>}
                            {copy}
                            {revealable && (
                                <InputGroupButton
                                    size="icon-xs"
                                    aria-label={t(
                                        revealed ? 'forms.fields.password.hide' : 'forms.fields.password.show',
                                    )}
                                    aria-controls={id}
                                    aria-pressed={revealed}
                                    disabled={disabled}
                                    onClick={() => setRevealed((shown) => !shown)}
                                >
                                    {revealed ? <EyeOffIcon /> : <EyeIcon />}
                                </InputGroupButton>
                            )}
                        </InputGroupAddon>
                    )}
                    <AffixActions actions={suffixActions} align="inline-end" />
                </InputGroup>
            ) : (
                <Input {...input} className={controlState({ readOnly, disabled })} />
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
 * one, replaces it, which a money mask shows grouped.
 */
function useNumberText(value: FormDataConvertible, money: MoneyMask | undefined) {
    const shownOf = (written: FormDataConvertible) => (money ? formatMoney(written, money) : textOf(written));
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
