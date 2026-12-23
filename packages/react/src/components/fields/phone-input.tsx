import { errorId, type FieldProps, type PhoneInput, textValue } from '@halogenhq/core';
import { formatPhone, movePhone, phoneCountries, readPhone } from '@halogenhq/core/phone';
import type { FormDataConvertible } from '@inertiajs/core';
import { useMemo, useState } from 'react';
import { controlState, groupControlState } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { ComboboxEmpty } from '@/components/patterns/combobox-empty';
import { PopupSearch } from '@/components/patterns/popup-search';
import { Combobox, ComboboxContent, ComboboxItem, ComboboxList, ComboboxTrigger } from '@/components/ui/combobox';
import { Field, FieldError } from '@/components/ui/field';
import {
    InputGroup,
    InputGroupAddon,
    InputGroupButton,
    InputGroupInput,
    InputGroupText,
} from '@/components/ui/input-group';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useListAnnouncement } from '@/hooks/use-list-announcement';
import { cn } from '@/lib/cn';
import { useLanguage, useTranslator } from '@/lib/i18n';

// The input keeps what the user types as it is, so that the caret never jumps, and groups the digits once they leave it.
export function PhoneInputField(props: FieldProps<PhoneInput>) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, required, placeholder, readOnly, format, countries, defaultCountry = null } = component;
    const { text, country, write } = usePhone(value, (written) => show(written, format, defaultCountry));
    const [group, setGroup] = useState<HTMLDivElement | null>(null);

    const type = (next: string, from = country) => {
        const read = readPhone(next, from);
        const written = textValue(component, read.value);
        write(next, read.country, written);
        onChange(written);
    };
    const settle = () => {
        const shown = formatPhone(text, format, country);
        if (shown) write(shown, country, value);
        onBlur?.();
    };
    const move = (next: string) => {
        const moved = movePhone(text, next);
        const { value: number } = readPhone(moved, next);
        const written = textValue(component, number);
        write(formatPhone(number, format, next) ?? moved, next, written);
        onChange(written);
    };

    return (
        <Field data-invalid={!!error}>
            <FieldHeading component={component} id={id} />
            <InputGroup
                ref={setGroup}
                aria-disabled={disabled || undefined}
                className={cn('h-control', controlState({ readOnly, disabled }))}
            >
                <InputGroupAddon align="inline-start">
                    <Country
                        countries={countries}
                        country={country}
                        withCallingCode={format === 'national'}
                        locked={disabled || !!readOnly}
                        anchor={group}
                        onChange={move}
                    />
                </InputGroupAddon>
                <InputGroupInput
                    id={id}
                    name={name}
                    type="tel"
                    dir="ltr"
                    value={text}
                    required={required}
                    disabled={disabled}
                    readOnly={readOnly ?? undefined}
                    placeholder={placeholder ?? undefined}
                    autoComplete={component.autocomplete ?? 'tel'}
                    className={cn('tabular-nums rtl:text-end', groupControlState({ disabled }))}
                    onChange={(event) => type(event.target.value)}
                    onBlur={settle}
                    aria-invalid={!!error}
                    aria-describedby={ariaDescribedBy}
                />
            </InputGroup>
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </Field>
    );
}

type Shown = { text: string; country: string | null };

function show(value: FormDataConvertible, format: PhoneInput['format'], defaultCountry: string | null): Shown {
    const stored = typeof value === 'string' ? value : '';
    const { country } = readPhone(stored, defaultCountry);
    return { text: formatPhone(stored, format, country) ?? stored, country };
}

// What the user typed and chose, until a value that the input didn't write, such as a reset one, replaces it.
function usePhone(value: FormDataConvertible, shownOf: (value: FormDataConvertible) => Shown) {
    const [shown, setShown] = useState(() => ({ ...shownOf(value), value }));
    if (shown.value !== value) setShown({ ...shownOf(value), value });
    const write = (text: string, country: string | null, written: FormDataConvertible) =>
        setShown({ text, country, value: written });
    return { ...shown, write };
}

type CountryProps = {
    countries: string[] | undefined;
    country: string | null;
    withCallingCode: boolean;
    locked: boolean;
    // The popup opens under the whole field.
    anchor: HTMLElement | null;
    onChange: (country: string) => void;
};

function Country({ countries, country, withCallingCode, locked, anchor, onChange }: CountryProps) {
    const t = useTranslator();
    const language = useLanguage();
    const announcement = useListAnnouncement();
    const sheet = useIsBelow('sm');
    const [button, setButton] = useState<HTMLButtonElement | null>(null);
    const [query, setQuery] = useState('');
    const offered = useMemo(() => phoneCountries(countries, language), [countries, language]);
    const byCode = useMemo(() => new Map(offered.map((each) => [each.code, each])), [offered]);
    // A pasted number may be of a country that the input doesn't offer, which the server then refuses.
    const chosen = country === null ? undefined : (byCode.get(country) ?? phoneCountries([country], language)[0]);
    // The name holds the text that the button shows, which a voice control user says.
    const label = chosen
        ? t('forms.fields.phone.country', { country: chosen.name, code: `${chosen.code} ${chosen.callingCode}` })
        : t('forms.fields.phone.pick');
    const shown = (
        <>
            <span>{chosen?.code ?? '—'}</span>{' '}
            {withCallingCode && chosen && <span className="text-muted-foreground">{chosen.callingCode}</span>}
        </>
    );
    if (locked || (offered.length === 1 && offered[0].code === country)) {
        return (
            <InputGroupText className="gap-1 ps-0.5 tabular-nums">
                <span className="sr-only">{chosen ? label : null}</span>
                <span aria-hidden="true" className="contents">
                    {shown}
                </span>
            </InputGroupText>
        );
    }
    return (
        <Combobox<string>
            items={offered.map(({ code, name, callingCode }) => ({
                value: code,
                label: name,
                keywords: [code, callingCode, callingCode.slice(1)],
            }))}
            value={country}
            onValueChange={(next) => {
                if (next && next !== country) onChange(next);
            }}
            announcement={announcement}
            presentation={sheet ? 'sheet' : 'popover'}
            // The search is the popup's, so it starts empty at each opening, and the focus goes back to the button.
            query={query}
            onQueryChange={setQuery}
            onOpenChange={(open: boolean) => {
                if (open) setQuery('');
            }}
            onOpenChangeComplete={(open: boolean) => {
                if (!open) button?.focus();
            }}
        >
            <ComboboxTrigger
                ref={setButton}
                aria-label={label}
                render={<InputGroupButton className="relative hit-area text-foreground tabular-nums" />}
            >
                {shown}
            </ComboboxTrigger>
            <ComboboxContent
                anchor={anchor}
                className="responsive-dialog min-w-64! data-[presentation=sheet]:h-dvh"
                aria-label={t('forms.fields.phone.pick')}
            >
                <PopupSearch
                    autoFocus={!sheet}
                    label={t('forms.fields.phone.search')}
                    placeholder={t('forms.fields.phone.search')}
                />
                <ComboboxEmpty>{t('forms.fields.phone.empty')}</ComboboxEmpty>
                <ComboboxList className="group-data-[presentation=sheet]/combobox-content:max-h-none">
                    {({ value }: { value: string }) => {
                        const { name, callingCode } = byCode.get(value)!;
                        return (
                            <ComboboxItem key={value} value={value} label={name}>
                                <span className="truncate">{name}</span>
                                <span dir="ltr" className="ms-auto text-muted-foreground tabular-nums">
                                    {callingCode}
                                </span>
                            </ComboboxItem>
                        );
                    }}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    );
}
