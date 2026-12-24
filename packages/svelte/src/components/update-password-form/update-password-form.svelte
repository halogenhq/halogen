<script module lang="ts">
    // The fields' ids differ from their names, since the profile above has its own `current_password`.
    const fields = ['current_password', 'password', 'password_confirmation'] as const;

    // Alone on its row, as wide as the two under it.
    const FIRST = '@md:col-span-2 @md:max-w-[calc(50%-0.5rem)]';
</script>

<script lang="ts">
    import { Form } from '@inertiajs/svelte';
    import { sectionId } from '@/components/fields/section.svelte';
    import { Section } from '@/components/patterns/section';
    import SubmitButton from '@/components/submit-button.svelte';
    import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import PasswordInput from './password-input.svelte';

    // The fields clear after each try, so that no password stays in the page.
    const panel = usePanel();
    const t = useTranslator();
</script>

<Form
    action={`${panel.current.path}/password`}
    method="put"
    options={{ preserveScroll: true }}
    resetOnSuccess
    resetOnError={[...fields]}
    novalidate
>
    {#snippet children({ errors, processing })}
        <Section id={sectionId(t('auth.profile.password.title'))} aside title={t('auth.profile.password.title')}>
            {#snippet footer()}
                <SubmitButton variant="outline" pending={processing}>{t('auth.profile.password.action')}</SubmitButton>
            {/snippet}
            <FieldGroup class="grid gap-x-4 @md:grid-cols-2">
                {#each fields as name (name)}
                    <Field data-invalid={!!errors[name]} class={cn(name === 'current_password' && FIRST)}>
                        <FieldLabel for={`update-${name}`}>{t(`auth.profile.password.fields.${name}`)}</FieldLabel>
                        <PasswordInput
                            revealable={!panel.current.withoutRevealablePasswords}
                            id={`update-${name}`}
                            {name}
                            autocomplete={name === 'current_password' ? 'current-password' : 'new-password'}
                            required
                            aria-invalid={!!errors[name]}
                        />
                        {#if errors[name]}<FieldError>{errors[name]}</FieldError>{/if}
                    </Field>
                {/each}
            </FieldGroup>
        </Section>
    {/snippet}
</Form>
