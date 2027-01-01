<script lang="ts">
    import type { DateTimePicker } from '@halogenhq/core';
    import { calendarProps } from '@halogenhq/core/date-time';
    import CalendarIcon from '@lucide/svelte/icons/calendar';
    import { DatePicker, DatePickerContent, DatePickerTrigger } from '@ui-sdk/svelte/date-picker';
    import { InsideLabel } from '@/components/fields/field-label';
    import Icon from '@/components/icon.svelte';
    import CalendarMonths from '@/components/patterns/calendar-months.svelte';
    import { useComboboxAnchor } from '@/components/ui/combobox';
    import { InputGroup, InputGroupAddon, InputGroupButton } from '@/components/ui/input-group';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import DateInput from './date-input.svelte';
    import { INPUT_WIDTH, inputWidth, POPUP } from './parts.svelte';

    let {
        component,
        id,
        label,
        labelInside,
        value,
        describedBy,
        invalid,
        disabled,
        zone,
        onChange,
        onBlur,
    }: {
        component: DateTimePicker;
        id: string;
        label: string;
        labelInside: boolean;
        value: string | null;
        describedBy?: string;
        invalid: boolean;
        disabled: boolean;
        zone: string;
        onChange: (date: string | null) => void;
        onBlur?: () => void;
    } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();
    const group = useComboboxAnchor();
</script>

<DatePicker
    {...calendarProps(component, zone)}
    locale={locale.current}
    bind:value={() => value, (next) => onChange(typeof next === 'string' ? next : null)}
    defaultMonth={value?.slice(0, 7) as `${number}-${number}` | undefined}
    {disabled}
    readOnly={component.readOnly ?? undefined}
>
    <InputGroup {...group.props} class={INPUT_WIDTH} style={inputWidth(component)}>
        {#if labelInside}<InsideLabel {id} {label} />{/if}
        <DateInput {id} required={component.required} aria-invalid={invalid} {describedBy} onblur={onBlur} />
        {#if component.prefixIcon}
            <InputGroupAddon align="inline-start">
                <Icon name={component.prefixIcon} aria-hidden="true" />
            </InputGroupAddon>
        {/if}
        <InputGroupAddon align="inline-end">
            {#if component.suffixIcon}<Icon name={component.suffixIcon} aria-hidden="true" />{/if}
            <DatePickerTrigger aria-label={t('forms.fields.date.choose', { label })}>
                {#snippet render({ props })}
                    <InputGroupButton {...props} size="icon-xs" variant="ghost">
                        <CalendarIcon aria-hidden="true" />
                    </InputGroupButton>
                {/snippet}
            </DatePickerTrigger>
        </InputGroupAddon>
    </InputGroup>
    <DatePickerContent anchor={group.current ?? undefined} class={POPUP}><CalendarMonths /></DatePickerContent>
</DatePicker>
