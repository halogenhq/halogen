<script lang="ts">
    import { errorId, type DateTimePicker, type FieldProps } from '@halogenhq/core';
    import { nativeText, toWire } from '@halogenhq/core/date-time';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { useTypedText } from '@/components/fields/use-typed-text.svelte';
    import Icon from '@/components/icon.svelte';
    import { Field, FieldError } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';
    import { cn } from '@/lib/cn';
    import { describedByAll, INPUT_WIDTH, inputWidth, usePickerZone, useZoneNote } from './parts.svelte';
    import ZoneNote from './zone-note.svelte';

    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<DateTimePicker> =
        $props();

    const zoneless = $derived(!!(component.withoutTime || component.withoutTimezone));
    const zone = usePickerZone(() => component);
    const length = $derived(component.withoutSeconds ? 16 : 19);
    const typed = useTypedText(
        () => value,
        (wire) => nativeText(typeof wire === 'string' ? wire : '', component, zone.current, length),
    );
    const note = useZoneNote(
        () => component,
        () => ({ date: typed.current.slice(0, 10) || null, time: typed.current.slice(11) || null }),
        () => zone.current,
        () => id,
    );

    const bound = (day: string, time: string) => (component.withoutTime ? day : `${day}T${time}`.slice(0, length));
    const control = $derived({
        id,
        name: component.name,
        type: component.withoutTime ? 'date' : 'datetime-local',
        step: component.withoutTime ? undefined : component.withoutSeconds ? 60 : 1,
        min: component.minDate ? bound(component.minDate, '00:00:00') : undefined,
        max: component.maxDate ? bound(component.maxDate, '23:59:59') : undefined,
        required: component.required,
        disabled,
        readonly: component.readOnly ?? undefined,
        'aria-invalid': !!error,
        'aria-describedby': describedByAll(note.current.zoneId, ariaDescribedBy),
        onblur: onBlur,
    });
    const box = $derived(component.withoutTime ? INPUT_WIDTH : 'max-w-80');

    function type(text: string | undefined) {
        const next = toWire(text ?? '', zoneless, zone.current) || null;
        typed.write(text ?? '', next);
        onChange(next);
    }
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    <div class="flex flex-wrap items-center gap-2" style={component.withoutTime ? inputWidth(component) : undefined}>
        {#if component.prefixIcon || component.suffixIcon}
            <InputGroup aria-disabled={disabled || undefined} class={box}>
                <InputGroupInput {...control} bind:value={() => typed.current, type} class="dark:scheme-dark" />
                {#if component.prefixIcon}
                    <InputGroupAddon align="inline-start">
                        <Icon name={component.prefixIcon} aria-hidden="true" />
                    </InputGroupAddon>
                {/if}
                {#if component.suffixIcon}
                    <InputGroupAddon align="inline-end">
                        <Icon name={component.suffixIcon} aria-hidden="true" />
                    </InputGroupAddon>
                {/if}
            </InputGroup>
        {:else}
            <Input {...control} bind:value={() => typed.current, type} class={cn('dark:scheme-dark', box)} />
        {/if}
        {#if note.current.offset}<ZoneNote id={note.current.zoneId!} offset={note.current.offset} />{/if}
    </div>
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
