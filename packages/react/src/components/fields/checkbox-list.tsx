import { http } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { FieldHeading } from '@/components/fields/field-label';
import { GridLayout, gridColumns } from '@/components/fields/grid';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldDescription, FieldError, FieldLabel, FieldSet } from '@/components/ui/field';
import { descriptionId, errorId } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';
import type { CheckboxList, FieldProps, SelectOption } from '@/types';

/** The props of a checkbox list beside the field contract: the resource's URL, under which a relationship's loads. */
type Props = FieldProps<CheckboxList> & { optionsUrl: string };

/**
 * A checkbox for each option under the field's label, laid out in the field's `columns`, whose value is the list of
 * the checked options' values. A relationship's options are the related records, which it loads once. A value that
 * no option shows, such as a related record that the user can't see, stays in the list. A `bulkToggleable` list
 * offers to check or uncheck every option at once.
 */
export function CheckboxListField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, helperText, bulkToggleable, relationship } = component;
    const related = useRelatedOptions(
        relationship ? `${props.optionsUrl}/fields/${encodeURIComponent(name)}/options` : null,
    );
    const options = related?.options ?? component.options ?? [];
    const checked = Array.isArray(value) ? value.map(String) : [];
    const shown = new Set(options.map((option) => option.value));
    const allChecked = options.length > 0 && options.every((option) => checked.includes(option.value));
    const t = useTranslator();

    const check = (key: string, on: boolean) =>
        onChange(on ? [...checked.filter((other) => other !== key), key] : checked.filter((other) => other !== key));
    const checkAll = () =>
        onChange(
            allChecked
                ? checked.filter((key) => !shown.has(key))
                : [...checked, ...options.map((option) => option.value).filter((key) => !checked.includes(key))],
        );

    return (
        <FieldSet data-invalid={!!error}>
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            {bulkToggleable && options.length > 0 && (
                <Button
                    type="button"
                    variant="link"
                    size="sm"
                    className="h-auto self-start p-0"
                    disabled={disabled}
                    onClick={checkAll}
                >
                    {allChecked
                        ? t('forms.fields.checkbox_list.deselect_all')
                        : t('forms.fields.checkbox_list.select_all')}
                </Button>
            )}
            <GridLayout
                columns={gridColumns(component.columns ?? {})}
                role="group"
                aria-labelledby={`${id}-legend`}
                aria-describedby={ariaDescribedBy}
                className="gap-3"
            >
                {options.map((option, index) => {
                    // The first checkbox has the field's id, which a failed save focuses.
                    const optionId = index === 0 ? id : `${id}-${index}`;
                    return (
                        <Field key={option.value} orientation="horizontal">
                            <Checkbox
                                id={optionId}
                                checked={checked.includes(option.value)}
                                onCheckedChange={(on) => check(option.value, on === true)}
                                onBlur={onBlur}
                                disabled={disabled}
                                aria-invalid={!!error}
                            />
                            <FieldLabel htmlFor={optionId} className="font-normal">
                                {option.label}
                            </FieldLabel>
                        </Field>
                    );
                })}
            </GridLayout>
            {related?.failed && <FieldDescription role="alert">{t('forms.fields.select.failed')}</FieldDescription>}
            {related?.loaded && !related.failed && options.length === 0 && (
                <FieldDescription>{t('forms.fields.select.empty')}</FieldDescription>
            )}
            {helperText && <FieldDescription id={descriptionId(id)}>{helperText}</FieldDescription>}
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

type RelatedOptions = { options: SelectOption[]; loaded: boolean; failed: boolean };

/** The related records that a relationship's list offers, from the field-options endpoint at `url`. */
function useRelatedOptions(url: string | null): RelatedOptions | null {
    const [state, setState] = useState<RelatedOptions>({ options: [], loaded: false, failed: false });

    useEffect(() => {
        if (url === null) return;
        const controller = new AbortController();
        // Inertia's client, which sends the XSRF token and runs the app's request handlers.
        http.getClient()
            .request({ method: 'get', url, headers: { Accept: 'application/json' }, signal: controller.signal })
            .then((response) =>
                setState({ options: JSON.parse(response.data) as SelectOption[], loaded: true, failed: false }),
            )
            .catch(() => {
                if (!controller.signal.aborted) setState({ options: [], loaded: true, failed: true });
            });
        return () => controller.abort();
    }, [url]);

    return url === null ? null : state;
}
