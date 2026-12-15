import { trim, descriptionId, errorId, type CheckboxList, type FieldProps, type SelectOption } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { useState } from 'react';
import { controlState, fieldSurface } from '@/components/fields/control-state';
import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
import { ChoiceGrid } from '@/components/fields/grid';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldContent, FieldDescription, FieldError, FieldLabel, FieldSet } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

// A relationship's options load under the resource's URL.
type Props = FieldProps<CheckboxList> & { optionsUrl: string };

// A value that no option shows, such as a related record that the user can't see, stays in the list.
export function CheckboxListField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { name, bulkToggleable, relationship, searchable, maxItems } = component;
    const related = useRelatedOptions(
        relationship ? `${props.optionsUrl}/fields/${encodeURIComponent(name)}/options` : null,
    );
    const [search, setSearch] = useState('');
    const all = related?.options ?? component.options ?? [];
    const query = trim(search).toLocaleLowerCase();
    const options = query ? all.filter((option) => option.label.toLocaleLowerCase().includes(query)) : all;
    const descriptions = component.descriptions ?? {};
    const disabledOptions = new Set(component.disabledOptions ?? []);
    const checked = Array.isArray(value) ? value.map(String) : [];
    const enabled = options.filter((option) => !disabledOptions.has(option.value));
    const shown = new Set(enabled.map((option) => option.value));
    const allChecked = enabled.length > 0 && enabled.every((option) => checked.includes(option.value));
    const full = maxItems != null && checked.length >= maxItems;
    const t = useTranslator();

    const check = (key: string, on: boolean) =>
        onChange(on ? [...checked.filter((other) => other !== key), key] : checked.filter((other) => other !== key));
    const checkAll = () =>
        onChange(
            allChecked
                ? checked.filter((key) => !shown.has(key))
                : [...checked, ...enabled.map((option) => option.value).filter((key) => !checked.includes(key))],
        );

    return (
        <FieldSet data-invalid={!!error}>
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            {searchable && (
                <Input
                    type="search"
                    value={search}
                    onChange={(event) => setSearch(event.target.value)}
                    placeholder={t('forms.fields.select.search')}
                    aria-label={t('forms.fields.checkbox_list.search', { label: component.label })}
                    aria-controls={`${id}-options`}
                    disabled={disabled}
                    className={cn('h-control', controlState({ disabled }))}
                />
            )}
            {bulkToggleable && enabled.length > 0 && maxItems == null && (
                <Button
                    type="button"
                    variant="link"
                    size="sm"
                    className="h-auto self-start p-0 text-primary-text"
                    disabled={disabled}
                    onClick={checkAll}
                >
                    {allChecked
                        ? t('forms.fields.checkbox_list.deselect_all')
                        : t('forms.fields.checkbox_list.select_all')}
                </Button>
            )}
            <ChoiceGrid
                id={`${id}-options`}
                columns={gridColumns(component.columns ?? {})}
                direction={component.gridDirection}
                role="group"
                aria-labelledby={`${id}-legend`}
                aria-describedby={ariaDescribedBy}
                className="gap-3"
            >
                {options.map((option, index) => {
                    // The first checkbox has the field's id, which a failed save focuses.
                    const optionId = index === 0 ? id : `${id}-${index}`;
                    const isChecked = checked.includes(option.value);
                    const description = descriptions[option.value];
                    return (
                        <Field key={option.value} orientation="horizontal">
                            <Checkbox
                                id={optionId}
                                checked={isChecked}
                                onCheckedChange={(on) => check(option.value, on === true)}
                                onBlur={onBlur}
                                disabled={disabled || disabledOptions.has(option.value) || (full && !isChecked)}
                                aria-invalid={!!error}
                                aria-describedby={description ? descriptionId(optionId) : undefined}
                                className={fieldSurface}
                            />
                            <FieldContent>
                                <FieldLabel htmlFor={optionId} className="font-normal">
                                    {option.label}
                                </FieldLabel>
                                {description && (
                                    <FieldDescription id={descriptionId(optionId)}>{description}</FieldDescription>
                                )}
                            </FieldContent>
                        </Field>
                    );
                })}
            </ChoiceGrid>
            {query && options.length === 0 && (
                <FieldDescription role="status">{t('forms.fields.checkbox_list.empty')}</FieldDescription>
            )}
            {related?.failed && <FieldDescription role="alert">{t('forms.fields.select.failed')}</FieldDescription>}
            {related?.loaded && !related.failed && options.length === 0 && (
                <FieldDescription>{t('forms.fields.select.empty')}</FieldDescription>
            )}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

type RelatedOptions = { options: SelectOption[]; loaded: boolean; failed: boolean };

// Waits for a save in flight, whose flashed errors the two requests would otherwise race for (see `afterWrites`).
function useRelatedOptions(url: string | null): RelatedOptions | null {
    const { data, error, loading } = useJson<SelectOption[]>(url);
    return url === null ? null : { options: data ?? [], loaded: !loading, failed: error !== undefined };
}
