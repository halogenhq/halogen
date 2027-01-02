import {
    descriptionId,
    errorId,
    fieldUrl,
    titleId,
    type CheckboxList,
    type CheckboxListOptions,
    type FieldProps,
    type SelectOption,
} from '@halogenhq/core';
import { findOptions, optionsNotice, toggleKeys, type OptionsNotice } from '@halogenhq/core/choices';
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
// `notice` stands for the options that the form around the list found for it and that are none.
type Props = FieldProps<CheckboxList> & { optionsUrl: string; recordKey?: string; notice?: OptionsNotice | null };

// A value that no option shows, such as a related record that the user can't see, stays in the list. A disabled option
// keeps its state, checked or not.
export function CheckboxListField(props: Props) {
    const { component, value, onChange, onBlur, id, ariaDescribedBy, error, disabled } = props;
    const { bulkToggleable, cards, searchable, maxItems } = component;
    const loaded = useLoadedChoices(component, props.optionsUrl, props.recordKey);
    const [search, setSearch] = useState('');
    const source = loaded?.choices ?? component;
    const descriptions = component.descriptions ?? {};
    const { options, optionGroups: groups } = findOptions(source, search, descriptions);
    const shownOptions = [...options, ...groups.flatMap((group) => group.options)];
    const disabledOptions = new Set(source.disabledOptions);
    const checked = Array.isArray(value) ? value.map(String) : [];
    const full = maxItems != null && checked.length >= maxItems;
    const t = useTranslator();
    const offered = [...(source.options ?? []), ...(source.optionGroups ?? []).flatMap((group) => group.options)];
    const notice = props.notice ?? (loaded && optionsNotice({ ...loaded, options: offered }, t));

    const check = (key: string, on: boolean) =>
        onChange(on ? [...checked.filter((other) => other !== key), key] : checked.filter((other) => other !== key));
    const selectAll = (options: SelectOption[], buttonProps?: ComponentProps<typeof Button>) => {
        const keys = options.map((option) => option.value).filter((key) => !disabledOptions.has(key));
        if (!bulkToggleable || keys.length === 0 || maxItems != null) return null;
        return (
            <Button
                type="button"
                variant="link"
                size="sm"
                className="-my-1.5 px-0"
                disabled={disabled}
                onClick={() => onChange(toggleKeys(checked, keys))}
                {...buttonProps}
            >
                {keys.every((key) => checked.includes(key))
                    ? t('forms.fields.checkbox_list.deselect_all')
                    : t('forms.fields.checkbox_list.select_all')}
            </Button>
        );
    };
    const selectsAll = selectAll(shownOptions);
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
                        // The card has the ring.
                        className={cn(cards && 'focus-visible:ring-0')}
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
            {selectsAll}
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
                className={cn('flex flex-col gap-4', shownOptions.length === 0 && 'absolute')}
            >
                {options.length > 0 && grid(options, {})}
                {groups.map((group, index) => {
                    const headingId = `${id}-group-${index}`;
                    const buttonId = `${headingId}-all`;
                    return (
                        <div key={index} className="flex flex-col gap-2">
                            <div className="flex items-baseline justify-between gap-4">
                                <p id={headingId} className="text-sm font-medium text-muted-foreground">
                                    {group.label}
                                </p>
                                {selectAll(group.options, {
                                    id: buttonId,
                                    'aria-labelledby': `${buttonId} ${headingId}`,
                                })}
                            </div>
                            {grid(group.options, { role: 'group', 'aria-labelledby': headingId })}
                        </div>
                    );
                })}
            </div>
            {search.trim() && shownOptions.length === 0 && !notice && (
                <FieldDescription role="status">{t('forms.fields.checkbox_list.empty')}</FieldDescription>
            )}
            {notice && <FieldDescription role={notice.role}>{notice.text}</FieldDescription>}
            <FieldHelperText component={component} id={id} value={value} />
            <FieldError id={errorId(id)}>{error}</FieldError>
        </FieldSet>
    );
}

type LoadedChoices = { choices: CheckboxListOptions; loaded: boolean; failed: boolean };

// A relationship answers its records as options, and a related value the options of the record with their groups and
// the disabled ones.
function useLoadedChoices(component: CheckboxList, optionsUrl: string, recordKey?: string): LoadedChoices | null {
    const loads = component.relationship !== undefined || component.recordOptions === true;
    const url = loads ? fieldUrl(optionsUrl, component.name, 'options', recordKey) : null;
    const { data, error, loading } = useJson<SelectOption[] | CheckboxListOptions>(url);
    if (url === null) return null;
    return {
        choices: Array.isArray(data) ? { options: data } : (data ?? {}),
        loaded: !loading,
        failed: error !== undefined,
    };
}
