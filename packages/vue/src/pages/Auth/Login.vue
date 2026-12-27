<script lang="ts">
import { isBuiltin, type Component } from '@halogenhq/core';
import { hasHint } from '@halogenhq/core/form-control';

// The plain login form that the page draws before the bundle runs, which posts without it.
const FRAME = 'form[data-halogen-login]';

// The password's label line takes the link unless the host's form gives that line something else, or has no such field.
function hasRoomForLink(component: Component) {
    return (
        isBuiltin(component) &&
        component.component === 'TextInput' &&
        component.name === 'password' &&
        !component.hiddenLabel &&
        !component.inlineLabel &&
        !component.hintActions?.length &&
        !hasHint(component)
    );
}
</script>

<script setup lang="ts">
import {
    clearLoginError,
    frameDraft,
    translator,
    withoutRequiredMarks,
    type AuthLoginProps,
    type SharedProps,
} from '@halogenhq/core';
import { isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { Link, router } from '@inertiajs/vue3';
import { computed, h, onBeforeMount, onMounted, ref } from 'vue';
import { AUTH_LINK, AuthLink, ON_CARD, WRAPS } from '@/components/auth-link';
import FormRenderer from '@/components/form/form-renderer.vue';
import Icon from '@/components/icon.vue';
import PasskeyLogin from '@/components/passkey-login.vue';
import Banner from '@/components/patterns/banner.vue';
import { Button } from '@/components/patterns/button';
import { RenderHook } from '@/components/render-hook';
import SubmitButton from '@/components/submit-button.vue';
import { FieldDescription, FieldGroup, FieldSeparator } from '@/components/ui/field';
import AuthLayout from '@/layouts/auth-layout.vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';
import { useWhileMounted } from '@/lib/use-while-mounted';
import type { PageLayout } from '@/types';

// This form takes the plain form's place, with what the user typed there and the focus of the field they were in. A
// button of the panel's social login is a plain link, since the redirect leaves the application.
defineOptions({
    layout: (props: SharedProps): PageLayout => [AuthLayout, { title: translator(props)('auth.login.title') }],
});
const {
    form,
    url,
    idleTimeout,
    requestPasswordResetUrl,
    registrationUrl,
    passkeyLoginUrl,
    socialProviders = [],
} = defineProps<AuthLoginProps>();
const t = useTranslator();
const panel = usePanel();
const passkeys = computed(() => !!passkeyLoginUrl && isPasskeySupported());
const hasButtons = computed(() => passkeys.value || socialProviders.length > 0);
// The login field's autofill offers the user's passkeys too.
const components = computed(() => {
    const shown = withoutRequiredMarks(form?.components ?? []);
    return passkeys.value
        ? shown.map((component) =>
              component.component === 'TextInput' && 'name' in component && component.name === panel.value.loginField
                  ? { ...component, autocomplete: 'username webauthn' }
                  : component,
          )
        : shown;
});
const onLabel = computed(() => !!form?.components.some(hasRoomForLink));
const labelLinks = computed(() => {
    const href = requestPasswordResetUrl;
    return onLabel.value && href
        ? { password: () => h(AuthLink, { href }, () => t('auth.login.forgot_password')) }
        : undefined;
});
const store = useFormStore(() => ({ components: components.value, operation: 'create' }));
const processing = useFormSelector(store, (form) => form.processing);
useWhileMounted(() => clearLoginError(store, panel.value.loginField));
const focused = ref<string>();

const submit = () => url && store.submit('post', url, { onSuccess: () => router.flushAll() });
const remembers = () => store.getSnapshot().values.remember === true;

// Before the fields mount, whose autofocus would take the focus from the plain form's field.
onBeforeMount(() => {
    const active = document.activeElement;
    if (active instanceof HTMLInputElement && active.closest(FRAME)) focused.value = active.name;
});

// As this form mounts, so that nothing typed while it renders is lost: the browser hands over no key before the render
// that the new state starts is done.
onMounted(() => {
    const plain = document.querySelector<HTMLFormElement>(FRAME);
    if (!plain) return;
    const { fields } = store.getSnapshot();
    for (const [name, value] of Object.entries(frameDraft(new FormData(plain), panel.value.loginField))) {
        if (fields.some((field) => field.name === name)) store.setValue(name, value);
    }
    plain.closest('[data-halogen-shell]')?.remove();
});
</script>

<template>
    <Banner v-if="idleTimeout">{{ t('auth.login.idle', { count: Math.floor(idleTimeout / 60) }) }}</Banner>
    <RenderHook hook="loginFormBefore" />
    <form v-if="form && url" novalidate @submit.prevent="submit">
        <FieldGroup>
            <FormRenderer
                :store="store"
                :resource-url="url"
                :columns="form.columns"
                :autofocus="focused"
                :label-links="labelLinks"
            />
            <SubmitButton :pending="processing" class="w-full">{{ t('auth.login.actions.login') }}</SubmitButton>
            <AuthLink v-if="!onLabel && requestPasswordResetUrl" :href="requestPasswordResetUrl">
                {{ t('auth.login.forgot_password') }}
            </AuthLink>
        </FieldGroup>
    </form>
    <FieldDescription v-else-if="!hasButtons">{{ t('auth.login.unavailable') }}</FieldDescription>
    <template v-if="hasButtons">
        <FieldSeparator v-if="form" :class="ON_CARD">{{ t('auth.login.or') }}</FieldSeparator>
        <div class="flex flex-col gap-2">
            <PasskeyLogin
                v-if="passkeys && passkeyLoginUrl"
                :url="passkeyLoginUrl"
                :remembers="remembers"
                :has-field="!!form"
            />
            <Button v-for="provider in socialProviders" :key="provider.name" variant="outline" :class="WRAPS">
                <template #render="{ props, children }">
                    <a :href="provider.url" v-bind="props"><component :is="children" /></a>
                </template>
                <Icon v-if="provider.icon" :name="provider.icon" />
                {{ t('auth.login.continue_with', { provider: provider.label }) }}
            </Button>
        </div>
    </template>
    <FieldDescription v-if="registrationUrl" class="text-center nth-last-2:mt-0">
        {{ t('auth.login.no_account') }}
        <Link :href="registrationUrl" :class="AUTH_LINK">{{ t('auth.login.sign_up') }}</Link>
    </FieldDescription>
    <RenderHook hook="loginFormAfter" />
</template>
