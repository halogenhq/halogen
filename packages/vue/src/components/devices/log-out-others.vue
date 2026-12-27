<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import { ref } from 'vue';
import PasswordInput from '@/components/password-input.vue';
import { Button } from '@/components/patterns/button';
import { ResponsiveDialog, ResponsiveDialogContent } from '@/components/patterns/responsive-dialog';
import SubmitButton from '@/components/submit-button.vue';
import { DialogDescription, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// The server takes the password with the request, since ending the other sessions hashes it again.
const { url } = defineProps<{ url: string }>();
const panel = usePanel();
const t = useTranslator();
const open = ref(false);
</script>

<template>
    <Button variant="outline" @click="open = true">{{ t('auth.devices.action') }}</Button>
    <ResponsiveDialog v-model:open="open">
        <ResponsiveDialogContent class="sm:max-w-sm!">
            <DialogHeader class="pe-8">
                <DialogTitle>{{ t('auth.devices.confirm.title') }}</DialogTitle>
                <DialogDescription>{{ t('auth.devices.confirm.description') }}</DialogDescription>
            </DialogHeader>
            <Form
                v-slot="{ errors, processing }"
                :action="url"
                method="delete"
                :options="{ preserveScroll: true }"
                reset-on-error
                v-bind="{ novalidate: true }"
                class="flex flex-col gap-4"
                @success="open = false"
            >
                <Field :data-invalid="!!errors.password">
                    <FieldLabel for="devices-password">
                        {{ t('auth.profile.password.fields.current_password') }}
                    </FieldLabel>
                    <PasswordInput
                        id="devices-password"
                        :revealable="!panel.withoutRevealablePasswords"
                        :invalid="!!errors.password"
                        name="password"
                        autocomplete="current-password"
                        required
                    />
                    <FieldError>{{ errors.password }}</FieldError>
                </Field>
                <DialogFooter>
                    <Button type="button" variant="outline" @click="open = false">{{ t('actions.cancel') }}</Button>
                    <SubmitButton :pending="processing">{{ t('auth.devices.action') }}</SubmitButton>
                </DialogFooter>
            </Form>
        </ResponsiveDialogContent>
    </ResponsiveDialog>
</template>
