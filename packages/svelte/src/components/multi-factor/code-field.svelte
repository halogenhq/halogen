<script lang="ts">
    import type { OneTimeCodeInput } from '@halogenhq/core';
    import FieldFrame from '@/components/fields/field-frame.svelte';
    import OneTimeCodeInputField from '@/components/fields/one-time-code-input.svelte';
    import { useTranslator } from '@/lib/i18n';

    // `code` in the form, which phones and password managers fill, and which submits the form once the last digit is in.
    let { length, error, disabled }: { length: number; error?: string; disabled: boolean } = $props();
    const t = useTranslator();
    let code = $state('');
    const component = $derived<OneTimeCodeInput>({
        name: 'code',
        label: t('auth.multi_factor.code'),
        required: true,
        withoutRequiredMark: true,
        length,
        submitOnCompletion: true,
        autofocus: true,
    });
</script>

<FieldFrame id="mfa-code" {component} value={code} {error} {disabled}>
    <OneTimeCodeInputField
        id="mfa-code"
        {component}
        value={code}
        {error}
        {disabled}
        onChange={(value: unknown) => (code = value == null ? '' : String(value))}
    />
</FieldFrame>
