<script lang="ts">
// The fields' ids differ from their names, since the profile above has its own `current_password`.
const FIELDS = ['current_password', 'password', 'password_confirmation'] as const;

// Alone on its row, as wide as the two under it.
const FIRST = '@md:col-span-2 @md:max-w-[calc(50%-0.5rem)]';
</script>

<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import { sectionId } from '@/components/fields/section.vue';
import PasswordInput from '@/components/password-input.vue';
import { Section } from '@/components/patterns/section';
import SubmitButton from '@/components/submit-button.vue';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// The fields clear after each try, so that no password stays in the page.
const panel = usePanel();
const t = useTranslator();
</script>

<template>
    <Form
        v-slot="{ errors, processing }"
        :action="`${panel.path}/password`"
        method="put"
        :options="{ preserveScroll: true }"
        reset-on-success
        :reset-on-error="[...FIELDS]"
        v-bind="{ novalidate: true }"
    >
        <Section :id="sectionId(t('auth.profile.password.title'))" aside :title="t('auth.profile.password.title')">
            <FieldGroup class="grid gap-x-4 @md:grid-cols-2">
                <Field
                    v-for="name in FIELDS"
                    :key="name"
                    :data-invalid="!!errors[name]"
                    :class="cn(name === 'current_password' && FIRST)"
                >
                    <FieldLabel :for="`update-${name}`">{{ t(`auth.profile.password.fields.${name}`) }}</FieldLabel>
                    <PasswordInput
                        :id="`update-${name}`"
                        :revealable="!panel.withoutRevealablePasswords"
                        :invalid="!!errors[name]"
                        :name="name"
                        :autocomplete="name === 'current_password' ? 'current-password' : 'new-password'"
                        required
                    />
                    <FieldError>{{ errors[name] }}</FieldError>
                </Field>
            </FieldGroup>
            <template #footer>
                <SubmitButton variant="outline" :pending="processing">
                    {{ t('auth.profile.password.action') }}
                </SubmitButton>
            </template>
        </Section>
    </Form>
</template>
