<script lang="ts">
    import { errorId, textValue, type FieldProps, type OneTimeCodeInput } from '@halogenhq/core';
    import { FieldHeading, FieldHelperText } from '@/components/fields/field-label';
    import { Field, FieldError } from '@/components/ui/field';
    import { InputOTP, InputOTPGroup, InputOTPSlot } from '@/components/ui/input-otp';

    // With `submitOnCompletion` the form submits after the store holds the whole code.
    let { id, component, value, error, disabled, onChange, onBlur, ariaDescribedBy }: FieldProps<OneTimeCodeInput> =
        $props();

    const code = $derived(value == null ? '' : String(value));
    let completed = false;

    $effect(() => {
        const { length } = code;
        if (!completed || length !== component.length) return;
        completed = false;
        (document.getElementById(id) as HTMLInputElement | null)?.form?.requestSubmit();
    });
</script>

<Field data-invalid={!!error} data-disabled={disabled || undefined}>
    <FieldHeading {id} {component} />
    <InputOTP
        {id}
        name={component.name}
        required={component.required}
        {disabled}
        readOnly={component.readOnly ?? undefined}
        autofocus={component.autofocus || undefined}
        maxLength={component.length}
        pattern="digits"
        autocomplete="one-time-code"
        value={code}
        aria-invalid={!!error}
        aria-describedby={ariaDescribedBy}
        class="w-full"
        onValueChange={(next: string) => onChange(textValue(component, next))}
        onValueCommit={() => (completed = !!component.submitOnCompletion)}
        onblur={onBlur}
    >
        {#each { length: component.length }, index (index)}
            <InputOTPGroup class="max-w-14 min-w-0 flex-1">
                <InputOTPSlot
                    {index}
                    aria-invalid={!!error || undefined}
                    class="h-12 w-full text-xl font-medium pointer-coarse:h-13"
                />
            </InputOTPGroup>
        {/each}
    </InputOTP>
    <FieldHelperText {id} {component} {value} />
    {#if error}<FieldError id={errorId(id)}>{error}</FieldError>{/if}
</Field>
