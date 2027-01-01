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
import { PasswordInput, PasswordInputControl, PasswordInputToggle } from '@ui-sdk/react/password-input';
import { CopyIcon, EyeIcon, EyeOffIcon } from 'lucide-react';
import { useState, type ChangeEvent, type KeyboardEvent, type ReactNode } from 'react';
import { FieldHeading, FieldHelperText, InsideLabel, useLabelInside } from '@/components/fields/field-label';
import { AffixActions, useHasAffixActions } from '@/components/fields/form-actions';
import { Icon } from '@/components/icon';
import { Suspense } from '@/components/suspense';
import { Field, FieldError } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import {
    InputGroup,
    InputGroupAddon,
    InputGroupButton,
    InputGroupInput,
    InputGroupText,
} from '@/components/ui/input-group';
import { Skeleton } from '@/components/ui/skeleton';
import { copyText } from '@/lib/clipboard';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

// A form without merge tags, such as the login form, loads no menu.
const MergeTagsMenu = lazyExport(() => import('@/components/fields/merge-tags-menu'), 'MergeTagsMenu');

// A number input reads what is typed in the page's formatting locale, as "1,5" in Vietnamese, and writes a JSON number,
// or the text as typed when the locale can't read it, which the server refuses as a field error. A money mask groups
// with its own separators whatever the locale. A password always starts empty, since the record never sends it.
export function TextInputField(props: FieldProps<TextInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, placeholder, maxLength, minLength, pattern, inputMode } = component;
    const { prefix, suffix, prefixIcon, suffixIcon, minValue, maxValue, readOnly } = component;
    const { prefixActions, suffixActions, mask, datalist, copyable, currency } = component;
    const money = mask && 'money' in mask ? mask.money : undefined;
    const shape = mask && 'pattern' in mask ? mask.pattern : undefined;
    const isNumber = isNumberInput(component);
    // A number in the page's locale is a spinbutton on a text input, as WAI-ARIA's pattern has it; a money mask's
    // fixed separators keep a plain text box.
    const spins = isNumber && !money;
    const isPassword = component.type === 'password';
    const revealable = isPassword && !!component.revealable;
    const t = useTranslator();
    const locale = useFormattingLocale();
    const show = (written: FormDataConvertible) => numberInputText(written, locale, component);
    const [numberText, setNumberText] = useNumberText(value, show, currency);
    const symbol = currency ? currencyAffix(locale, currency) : undefined;
    const prefixText = symbol?.side === 'start' ? symbol.symbol : prefix;
    const suffixText = symbol?.side === 'end' ? symbol.symbol : suffix;
    const hasActions = useHasAffixActions(prefixActions, suffixActions);
    const listId = datalist?.length ? `${id}-suggestions` : undefined;
    const width = fieldWidth(component);
    const labelInside = useLabelInside(component);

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
        inputMode: amountInputMode(component) ?? inputMode ?? (isNumber ? 'decimal' : undefined),
        list: listId,
        role: spins ? 'spinbutton' : undefined,
        'aria-valuenow': spins && typeof value === 'number' ? amountOf(value, component) : undefined,
        'aria-valuemin': spins ? amountOf(minValue, component) : undefined,
        'aria-valuemax': spins ? amountOf(maxValue, component) : undefined,
        autoCapitalize: component.autocapitalize ?? undefined,
        value: isNumber ? numberText : isPassword ? (typeof value === 'string' ? value : '') : textOf(value),
        onChange: (event: ChangeEvent<HTMLInputElement>) => {
            const text = event.target.value;
            if (!isNumber) return onChange(textValue(component, shape ? formatPattern(text, shape) : text));
            const next = readNumber(text, locale, component);
            setNumberText(text, next);
            onChange(next);
        },
        onKeyDown: (event: KeyboardEvent<HTMLInputElement>) => {
            // Up and Down step the number, while Left, Right, Home and End stay the caret's.
            const move = spins && !readOnly ? stepFromKey(event, { arrows: 'vertical' }) : null;
            if (!move?.direction) return;
            event.preventDefault();
            const range = { min: minValue ?? -Infinity, max: maxValue ?? Infinity, step: stepOf(component) };
            // Text whose digits a number would round, or that isn't one, stays as it is.
            const from = typeof value === 'string' ? readNumber(value) : value;
            if (typeof from === 'string') return;
            const next = stepBy(typeof from === 'number' ? from : (minValue ?? 0), move, range);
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
    const copies = !!copyable && !isPassword;
    const offersTags = !!component.mergeTags?.length;
    const tags = offersTags && !disabled && !readOnly ? component.mergeTags : undefined;
    const copy = copies && value != null && value !== '' && (
        <InputGroupButton
            size="icon-xs"
            aria-label={t('table.copy', { label: component.label })}
            onClick={() => copyText(textOf(amountOf(value, component)), t)}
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
                render={<InputGroup aria-disabled={disabled || undefined} className={width} />}
            >
                <PasswordInputControl render={<InputGroupInput {...control} />} />
                {children}
            </PasswordInput>
        ) : (
            // A disabled group is inactive as a whole, its prefix and suffix included.
            <InputGroup aria-disabled={disabled || undefined} className={width}>
                <InputGroupInput {...input} />
                {children}
            </InputGroup>
        );

    return (
        <Field data-invalid={!!error} data-disabled={disabled || undefined}>
            {!labelInside && <FieldHeading component={component} id={id} />}
            {labelInside ||
            prefixText ||
            suffixText ||
            prefixIcon ||
            suffixIcon ||
            revealable ||
            copies ||
            offersTags ||
            hasActions ? (
                group(
                    <>
                        {labelInside && <InsideLabel label={component.label} id={id} />}
                        {(prefixText || prefixIcon) && (
                            <InputGroupAddon align="inline-start">
                                {prefixText && (
                                    <InputGroupText>
                                        <bdi>{prefixText}</bdi>
                                    </InputGroupText>
                                )}
                                {prefixIcon && <Icon name={prefixIcon} aria-hidden="true" />}
                            </InputGroupAddon>
                        )}
                        <AffixActions actions={prefixActions} align="inline-start" />
                        {(suffixText || suffixIcon || revealable || copy || tags) && (
                            <InputGroupAddon align="inline-end">
                                {suffixIcon && <Icon name={suffixIcon} aria-hidden="true" />}
                                {suffixText && (
                                    <InputGroupText>
                                        <bdi>{suffixText}</bdi>
                                    </InputGroupText>
                                )}
                                {tags && (
                                    <Suspense fallback={<Skeleton className="size-6" />}>
                                        <MergeTagsMenu inputId={id} tags={tags} />
                                    </Suspense>
                                )}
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
                <Input {...input} className={width} />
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

// As the user typed it, until a value that the input didn't write, such as a reset one, or another currency replaces
// it, which shows as `shownOf` writes it.
function useNumberText(
    value: FormDataConvertible,
    shownOf: (written: FormDataConvertible) => string,
    currency: string | null | undefined,
) {
    const [text, setText] = useState(() => shownOf(value));
    const [shown, setShown] = useState(value);
    const [unit, setUnit] = useState(currency);
    if (shown !== value || unit !== currency) {
        setShown(value);
        setUnit(currency);
        setText(shownOf(value));
    }
    const write = (next: string, written: FormDataConvertible) => {
        setText(next);
        setShown(written);
    };
    return [text, write] as const;
}
