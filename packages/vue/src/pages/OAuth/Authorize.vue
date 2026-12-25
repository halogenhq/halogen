<script setup lang="ts">
import { translator, type OauthAuthorizeProps, type SharedProps } from '@halogenhq/core';
import { clientSite } from '@halogenhq/core/ai-access';
import { router } from '@inertiajs/vue3';
import { computed, ref, useId } from 'vue';
import { Narrowing, toggled } from '@/components/narrowing';
import { Button } from '@/components/patterns/button';
import SubmitButton from '@/components/submit-button.vue';
import { Avatar, AvatarFallback, AvatarImage } from '@/components/ui/avatar';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Field,
    FieldContent,
    FieldDescription,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import AuthLayout from '@/layouts/auth-layout.vue';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = OauthAuthorizeProps;

// A logged-in user lets a client act as them at one of the panel's servers, its MCP server or its HTTP API. Allow and
// Deny both post the answer, and the server sends the browser back to the client.
defineOptions({
    layout: (props: Props & SharedProps): PageLayout => {
        const t = translator(props);
        const client = props.client.name;
        return [
            AuthLayout,
            {
                title: t('oauth.consent.title', { client }),
                description: t(props.isStepUp ? 'oauth.consent.step_up' : 'oauth.consent.description', { client }),
            },
        ];
    },
});
const {
    url,
    request,
    client,
    server,
    redirectUri,
    scopes,
    resources,
    tenantOptions,
    selectedResources,
    selectedTenants,
} = defineProps<Props>();
const t = useTranslator();
const id = useId();
const site = computed(() => clientSite(client));
const ticked = ref(scopes.map((scope) => scope.scope));
const chosenResources = ref(selectedResources.length > 0 ? selectedResources : null);
const chosenTenants = ref(selectedTenants ?? null);
const pending = ref<'allow' | 'deny'>();
const canAllow = computed(
    () => ticked.value.length > 0 && chosenResources.value?.length !== 0 && chosenTenants.value?.length !== 0,
);

function answer(allow: boolean) {
    pending.value = allow ? 'allow' : 'deny';
    router.post(
        url,
        {
            request,
            allow,
            scopes: ticked.value,
            resources: chosenResources.value ?? [],
            tenants: chosenTenants.value ?? [],
        },
        { onFinish: () => (pending.value = undefined) },
    );
}
</script>

<template>
    <div class="flex items-center gap-3">
        <Avatar size="lg">
            <AvatarImage v-if="client.logoUri" :src="client.logoUri" alt="" referrerpolicy="no-referrer" />
            <AvatarFallback>{{ client.name.slice(0, 2).toUpperCase() }}</AvatarFallback>
        </Avatar>
        <div class="flex min-w-0 flex-col">
            <span class="font-medium wrap-anywhere">{{ client.name }}</span>
            <a
                v-if="site"
                :href="site"
                target="_blank"
                rel="noopener noreferrer"
                class="w-fit text-sm wrap-anywhere text-muted-foreground underline underline-offset-4 hover:text-foreground"
                >{{ client.host }}</a
            >
            <span v-else class="text-sm wrap-anywhere text-muted-foreground">{{ client.host }}</span>
        </div>
    </div>
    <p class="text-sm text-muted-foreground">{{ t('oauth.consent.host', { host: client.host }) }}</p>
    <p class="text-sm text-muted-foreground">{{ t('oauth.consent.server', { server: server.label }) }}</p>
    <FieldGroup>
        <FieldSet class="pointer-coarse:gap-6">
            <FieldLegend variant="label">{{ t('oauth.consent.scopes') }}</FieldLegend>
            <Field v-for="scope in scopes" :key="scope.scope" orientation="horizontal">
                <Checkbox
                    :id="`${id}-scope-${scope.scope}`"
                    :checked="ticked.includes(scope.scope)"
                    :disabled="scope.isGranted || pending !== undefined"
                    @checked-change="(on) => (ticked = toggled(ticked, scope.scope, on === true))"
                />
                <FieldContent>
                    <FieldLabel :for="`${id}-scope-${scope.scope}`" class="font-normal">{{ scope.label }}</FieldLabel>
                    <FieldDescription v-if="scope.isGranted">{{ t('oauth.consent.granted') }}</FieldDescription>
                </FieldContent>
            </Field>
        </FieldSet>
        <Narrowing
            v-if="resources.length > 0"
            :id="`${id}-resource`"
            v-model:chosen="chosenResources"
            :legend="t('oauth.consent.resources')"
            :all="t('oauth.consent.all_resources')"
            :some="t('oauth.consent.chosen_resources')"
            :options="resources.map(({ slug, label }) => ({ value: slug, label }))"
            :disabled="pending !== undefined"
        />
        <Narrowing
            v-if="tenantOptions?.length"
            :id="`${id}-tenant`"
            v-model:chosen="chosenTenants"
            :legend="t('oauth.consent.tenants')"
            :all="t('oauth.consent.all_tenants')"
            :some="t('oauth.consent.chosen_tenants')"
            :options="tenantOptions"
            :disabled="pending !== undefined"
        />
    </FieldGroup>
    <p class="text-sm break-all text-muted-foreground">{{ t('oauth.consent.redirect', { uri: redirectUri }) }}</p>
    <div class="flex flex-col-reverse gap-2 sm:flex-row sm:justify-end">
        <Button variant="outline" :disabled="pending !== undefined" @click="answer(false)">
            {{ t('oauth.consent.deny') }}
        </Button>
        <SubmitButton
            :pending="pending === 'allow'"
            :disabled="!canAllow || pending !== undefined"
            @click="answer(true)"
        >
            {{ t('oauth.consent.allow') }}
        </SubmitButton>
    </div>
</template>
