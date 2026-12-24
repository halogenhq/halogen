<script lang="ts">
    import type { DateTimePicker, TimePicker } from '@halogenhq/core';
    import { steppedTimes, withSeconds } from '@halogenhq/core/date-time';
    import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
    import { useFormattingLocale } from '@/lib/format';
    import { useTranslator } from '@/lib/i18n';
    import TimeBox from './time-box.svelte';

    let {
        component,
        label,
        id,
        value,
        describedBy,
        invalid,
        disabled,
        onChange,
        onBlur,
    }: {
        component: TimePicker | DateTimePicker;
        label: string;
        id?: string;
        value: string | null;
        describedBy?: string;
        invalid: boolean;
        disabled: boolean;
        onChange: (time: string | null) => void;
        onBlur?: () => void;
    } = $props();
    const t = useTranslator();
    const locale = useFormattingLocale();

    const name = $derived(id ? undefined : t('forms.fields.date.time', { label }));
    const digits = $derived(component.withoutSeconds ? 5 : 8);
    const bounds = $derived(
        'minTime' in component || 'maxTime' in component ? { min: component.minTime, max: component.maxTime } : {},
    );

    const current = $derived(value === null ? null : withSeconds(value));
    const items = $derived.by(() => {
        if (!component.minutesStep) return null;
        const times = steppedTimes(component.minutesStep, bounds.min, bounds.max);
        const clock = new Intl.DateTimeFormat(locale.current, {
            hour: '2-digit',
            minute: '2-digit',
            timeZone: 'UTC',
        });
        const shown = current === null || times.includes(current) ? times : [current, ...times].sort();
        return shown.map((time) => ({ value: time, label: clock.format(Date.parse(`1970-01-01T${time}Z`)) }));
    });
</script>

{#if items}
    <Select
        virtualFocus
        {items}
        bind:value={() => current, (time) => onChange(time ?? null)}
        required={component.required}
        {disabled}
        readOnly={component.readOnly ?? undefined}
    >
        <!-- A definite width, which a range's end counts when it sizes its row, unlike a percentage. It is important over
        the registry's fit, which its merge keeps beside a name it doesn't know, and a field's full width for its
        children. -->
        <SelectTrigger
            {id}
            aria-label={name}
            aria-invalid={invalid}
            aria-describedby={describedBy}
            class="w-28! max-w-full tabular-nums"
            onblur={onBlur}
        >
            <SelectValue placeholder={t('forms.fields.date.time_placeholder')} />
        </SelectTrigger>
        <SelectContent>
            <SelectGroup>
                {#each items as item (item.value)}
                    <SelectItem value={item.value} class="tabular-nums">{item.label}</SelectItem>
                {/each}
            </SelectGroup>
        </SelectContent>
    </Select>
{:else}
    <TimeBox
        {id}
        locale={locale.current}
        aria-label={id ? label : name}
        bind:value={() => (value === null ? null : value.slice(0, digits)), (time) => onChange(time ?? null)}
        granularity={component.withoutSeconds ? 'minute' : 'second'}
        min={bounds.min?.slice(0, digits)}
        max={bounds.max?.slice(0, digits)}
        required={component.required}
        {disabled}
        readOnly={component.readOnly ?? undefined}
        {invalid}
        aria-describedby={describedBy}
        onfocusout={onBlur}
    />
{/if}
