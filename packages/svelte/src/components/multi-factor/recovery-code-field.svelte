<script lang="ts">
    import { Field, FieldError, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { useTranslator } from '@/lib/i18n';

    let { error, disabled }: { error?: string; disabled: boolean } = $props();
    const t = useTranslator();
</script>

<Field data-invalid={!!error}>
    <FieldLabel for="mfa-recovery-code">{t('auth.multi_factor.recovery_code')}</FieldLabel>
    <Input
        id="mfa-recovery-code"
        name="recovery_code"
        autocomplete="off"
        spellcheck={false}
        autofocus
        required
        {disabled}
        aria-invalid={!!error}
        class="font-mono"
    />
    {#if error}<FieldError>{error}</FieldError>{/if}
</Field>
