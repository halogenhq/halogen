<script lang="ts">
    import { Field, FieldError, FieldLabel } from '@/components/ui/field';
    import { Input } from '@/components/ui/input';
    import { useTranslator } from '@/lib/i18n';

    let { error, disabled }: { error?: string; disabled: boolean } = $props();
    const t = useTranslator();
</script>

<Field data-invalid={!!error}>
    <FieldLabel for="confirm-password">{t('auth.password_confirmation.fields.password')}</FieldLabel>
    <Input
        id="confirm-password"
        name="password"
        type="password"
        autocomplete="current-password"
        autofocus
        required
        {disabled}
        aria-invalid={!!error}
    />
    {#if error}<FieldError>{error}</FieldError>{/if}
</Field>
