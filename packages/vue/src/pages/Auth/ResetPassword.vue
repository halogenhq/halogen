<script setup lang="ts">
import { translator, withoutRequiredMarks, type AuthResetPasswordProps, type SharedProps } from '@halogenhq/core';
import { Link } from '@inertiajs/vue3';
import FormRenderer from '@/components/form/form-renderer.vue';
import { Button } from '@/components/patterns/button';
import { RenderHook } from '@/components/render-hook';
import SubmitButton from '@/components/submit-button.vue';
import { FieldGroup } from '@/components/ui/field';
import AuthLayout from '@/layouts/auth-layout.vue';
import { useTranslator } from '@/lib/i18n';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';
import type { PageLayout } from '@/types';

type Props = AuthResetPasswordProps;

// The emailed link gives the address, which shows read-only. A link that expired offers a new one instead.
defineOptions({
    layout: (props: Props & SharedProps): PageLayout => {
        const t = translator(props);
        return [
            AuthLayout,
            props.isExpired
                ? {
                      title: t('auth.password_reset.expired.title'),
                      description: t('auth.password_reset.expired.description'),
                  }
                : { title: t('auth.password_reset.reset.title') },
        ];
    },
});
const { form, url, token, email, isExpired, requestPasswordResetUrl } = defineProps<Props>();
const t = useTranslator();
const store = useFormStore(() => ({
    components: withoutRequiredMarks(form.components),
    operation: 'create',
    record: { email },
}));
const processing = useFormSelector(store, (form) => form.processing);
const submit = () => store.submit('post', url, undefined, (values) => ({ ...values, token, email }));
</script>

<template>
    <Button v-if="isExpired" class="w-full">
        <template #render="{ props, children }">
            <Link :href="requestPasswordResetUrl" v-bind="props"><component :is="children" /></Link>
        </template>
        {{ t('auth.password_reset.expired.action') }}
    </Button>
    <template v-else>
        <RenderHook hook="resetPasswordFormBefore" />
        <form novalidate @submit.prevent="submit">
            <FieldGroup>
                <FormRenderer :store="store" :resource-url="url" :columns="form.columns" />
                <SubmitButton :pending="processing" class="w-full">
                    {{ t('auth.password_reset.reset.action') }}
                </SubmitButton>
            </FieldGroup>
        </form>
        <RenderHook hook="resetPasswordFormAfter" />
    </template>
</template>
