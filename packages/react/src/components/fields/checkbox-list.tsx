import {
    trim,
    descriptionId,
    errorId,
    fieldUrl,
    titleId,
    type CheckboxList,
    type CheckboxListOptions,
    type FieldProps,
    type OptionGroup,
    type SelectOption,
} from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import { useState, type ComponentProps } from 'react';
import { ChoiceCard } from '@/components/fields/choice-card';
import { FieldHeading, FieldHelperText, LEGEND_ROW } from '@/components/fields/field-label';
import { ChoiceGrid } from '@/components/fields/grid';
import { Button } from '@/components/patterns/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field, FieldContent, FieldDescription, FieldError, FieldLabel, FieldSet } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { cn } from '@/lib/cn';
import { useJson } from '@/lib/http';
import { useTranslator } from '@/lib/i18n';

// A relationship's options, and a related value's for the record that `recordKey` names, load under the resource's URL.
type Props = FieldProps<CheckboxList> & { optionsUrl: string; recordKey?: string };

type Choices = { options: SelectOption[]; optionGroups: OptionGroup[]; disabledOptions: string[] };

// A value that no option shows, such as a related record that the user can't see, stays in the list. A disabled option
// keeps its state, checked or not.
export function CheckboxListField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { bulkToggleable, cards, searchable, maxItems } = component;
    const loaded = useLoadedChoices(component, props.optionsUrl, props.recordKey);
    const [search, setSearch] = useState('');
    const source: Choices = loaded?.choices ?? {
        options: component.options ?? [],
        optionGroups: component.optionGroups ?? [],
        disabledOptions: component.disabledOptions ?? [],
    };
    const query = trim(search).toLocaleLowerCase();
    const matches = (options: SelectOption[]) =>
        query ? options.filter((option) => option.label.toLocaleLowerCase().includes(query)) : options;
    const options = matches(source.options);
    const groups = source.optionGroups
        .map((group) => ({ ...group, options: matches(group.options) }))
        .filter((group) => group.options.length > 0);
    const shownOptions = [...options, ...groups.flatMap((group) => group.options)];
    const descriptions = component.descriptions ?? {};
    const disabledOptions = new Set(source.disabledOptions);
    const checked = Array.isArray(value) ? value.map(String) : [];
    const enabled = shownOptions.filter((option) => !disabledOptions.has(option.value));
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
    const selectsAll = !!bulkToggleable && enabled.length > 0 && maxItems == null;
    const grid = (options: SelectOption[], gridProps: ComponentProps<'div'>) => (
        <ChoiceGrid
            columns={gridColumns(component.columns ?? {})}
            direction={component.gridDirection}
            className="gap-3"
            {...gridProps}
        >
            {options.map((option) => {
                // The first checkbox has the field's id, which a failed save focuses.
                const index = shownOptions.indexOf(option);
                const optionId = index === 0 ? id : `${id}-${index}`;
                const isChecked = checked.includes(option.value);
                const description = descriptions[option.value] ?? option.description;
                const unavailable = disabled || disabledOptions.has(option.value) || (full && !isChecked);
                const control = (
                    <Checkbox
                        id={optionId}
                        checked={isChecked}
                        onCheckedChange={(on) => check(option.value, on === true)}
                        onBlur={onBlur}
                        disabled={unavailable}
                        aria-invalid={!!error}
                        aria-labelledby={cards ? titleId(optionId) : undefined}
                        aria-describedby={description ? descriptionId(optionId) : undefined}
                    />
                );
                if (cards) {
                    const icon = component.icons?.[option.value] ?? option.icon;
                    const card = { id: optionId, option, description, icon, unavailable };
                    return (
                        <ChoiceCard key={option.value} {...card}>
                            {control}
                        </ChoiceCard>
                    );
                }
                return (
                    <Field
                        key={option.value}
                        orientation="horizontal"
                        className={cn(!description && 'choice-row')}
                        data-disabled={unavailable || undefined}
                    >
                        {control}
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
    );

    return (
        <FieldSet
            data-invalid={!!error}
            className={cn(selectsAll && [LEGEND_ROW, 'justify-between [&>:not(legend,button)]:basis-full'])}
        >
            <FieldHeading component={component} id={id} legendId={`${id}-legend`} />
            {selectsAll && (
                <Button
                    type="button"
                    variant="link"
                    size="sm"
                    className="-my-1.5 px-0"
                    disabled={disabled}
                    onClick={checkAll}
                >
                    {allChecked
                        ? t('forms.fields.checkbox_list.deselect_all')
                        : t('forms.fields.checkbox_list.select_all')}
                </Button>
            )}
            {searchable && (
                <Input
                    type="search"
                    value={search}
                    onChange={(event) => setSearch(event.target.value)}
                    placeholder={t('forms.fields.select.search')}
                    aria-label={t('forms.fields.checkbox_list.search', { label: component.label })}
                    aria-controls={`${id}-options`}
                    disabled={disabled}
                />
            )}
            <div
                id={`${id}-options`}
                role="group"
                aria-labelledby={`${id}-legend`}
                aria-describedby={ariaDescribedBy}
                className="flex flex-col gap-4"
            >
                {options.length > 0 && grid(options, {})}
                {groups.map((group, index) => {
                    const headingId = `${id}-group-${index}`;
                    return (
                        <div key={index} className="flex flex-col gap-2">
                            <p id={headingId} className="text-sm font-medium text-muted-foreground">
                                {group.label}
                            </p>
                            {grid(group.options, { role: 'group', 'aria-labelledby': headingId })}
                        </div>
                    );
                })}
            </div>
            {query && shownOptions.length === 0 && (
                <FieldDescription role="status">{t('forms.fields.checkbox_list.empty')}</FieldDescription>
            )}
            {loaded?.failed && <FieldDescription role="alert">{t('forms.fields.select.failed')}</FieldDescription>}
            {loaded?.loaded && !loaded.failed && !query && shownOptions.length === 0 && (
                <FieldDescription>{t('forms.fields.select.empty')}</FieldDescription>
            )}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

type LoadedChoices = { choices: Choices; loaded: boolean; failed: boolean };

// A relationship answers its records as options, and a related value the options of the record with their groups and
// the disabled ones.
function useLoadedChoices(component: CheckboxList, optionsUrl: string, recordKey?: string): LoadedChoices | null {
    const loads = component.relationship !== undefined || component.recordOptions === true;
    const url = loads ? fieldUrl(optionsUrl, component.name, 'options', recordKey) : null;
    const { data, error, loading } = useJson<SelectOption[] | CheckboxListOptions>(url);
    if (url === null) return null;
    const answer = Array.isArray(data) ? { options: data } : (data ?? {});
    return {
        choices: {
            options: answer.options ?? [],
            optionGroups: answer.optionGroups ?? [],
            disabledOptions: answer.disabledOptions ?? [],
        },
        loaded: !loading,
        failed: error !== undefined,
    };
}
