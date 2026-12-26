<script setup lang="ts">
import {
    afterVisits,
    fieldErrors,
    isConfirmationRequired,
    requestJson,
    type CreatedAccessToken,
    type NewAccessTokenOptions,
} from '@halogenhq/core';
import { confirmFirst } from '@halogenhq/core/password-confirmation';
import { scopeText } from '@halogenhq/core/ai-access';
import { router } from '@inertiajs/vue3';
import { ref, shallowRef, useId } from 'vue';
import CreatedToken from '@/components/ai-access/created-token.vue';
import { RequiredMark } from '@/components/fields/field-label';
import { Narrowing, RadioChoice, toggled } from '@/components/narrowing';
import { Button } from '@/components/patterns/button';
import SubmitButton from '@/components/submit-button.vue';
import { Checkbox } from '@/components/ui/checkbox';
import { DialogClose, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import {
    Field,
    FieldDescription,
    FieldError,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { RadioGroup } from '@/components/ui/radio-group';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// The answer alone holds the token, which the modal shows once. The confirm page returns here with the modal open
// again.
const { url, options } = defineProps<{ url: string; options: NewAccessTokenOptions }>();
// While it is, the modal stays, as it alone shows the token.
const pending = defineModel<boolean>('pending', { required: true });
const emit = defineEmits<{ done: [] }>();
const t = useTranslator();
const id = useId();
const name = ref('');
const scopes = ref(options.scopes.includes('read') ? ['read'] : []);
// The slugs and the keys that the user picks, or `null` for all of them.
const resources = ref<string[] | null>(null);
const tenants = ref<string[] | null>(null);
const days = ref(String(options.defaultExpiresInDays));
const errors = ref<Record<string, string>>({});
const created = shallowRef<CreatedAccessToken>();

function submit() {
    errors.value = {
        ...(resources.value?.length === 0 && { resources: t('ai.tokens.resources_required') }),
        ...(tenants.value?.length === 0 && { tenants: t('ai.tokens.tenants_required') }),
    };
    if (Object.keys(errors.value).length > 0) return;
    const onWaiting = (waiting: boolean) => (pending.value = waiting);
    confirmFirst({ requiresPasswordConfirmation: true }, create, { onWaiting });
}

async function create() {
    pending.value = true;
    await afterVisits();
    try {
        created.value = await requestJson<CreatedAccessToken>({
            method: 'post',
            url,
            data: {
                name: name.value,
                scopes: scopes.value,
                resources: resources.value ?? [],
                tenants: tenants.value ?? [],
                expiresInDays: Number(days.value),
            },
        });
        // The list shows the new token behind the modal, which keeps its plain text out of the page's props.
        router.reload({ only: ['aiAccess'] });
    } catch (failure) {
        if (isConfirmationRequired(failure)) return void router.visit(options.confirmUrl);
        const invalid = fieldErrors(failure);
        if (invalid) errors.value = invalid;
        else void toast({ status: 'danger', title: t('ai.tokens.failed') });
    } finally {
        pending.value = false;
    }
}
</script>

<template>
    <CreatedToken v-if="created" :created="created" @done="emit('done')" />
    <template v-else>
        <DialogHeader>
            <DialogTitle>{{ t('ai.tokens.new') }}</DialogTitle>
        </DialogHeader>
        <form novalidate @submit.prevent.stop="submit">
            <FieldGroup>
                <Field :data-invalid="!!errors.name">
                    <span class="flex items-baseline">
                        <FieldLabel :for="`${id}-name`">{{ t('ai.tokens.name') }}</FieldLabel>
                        <RequiredMark />
                    </span>
                    <Input
                        :id="`${id}-name`"
                        v-model="name"
                        :maxlength="255"
                        required
                        :aria-invalid="!!errors.name"
                        :aria-describedby="`${id}-name-hint`"
                    />
                    <FieldDescription :id="`${id}-name-hint`">{{ t('ai.tokens.name_hint') }}</FieldDescription>
                    <FieldError>{{ errors.name }}</FieldError>
                </Field>
                <FieldSet :data-invalid="!!errors.scopes">
                    <FieldLegend variant="label">{{ t('ai.tokens.scopes') }}</FieldLegend>
                    <Field v-for="scope in options.scopes" :key="scope" orientation="horizontal">
                        <Checkbox
                            :id="`${id}-scope-${scope}`"
                            :checked="scopes.includes(scope)"
                            @checked-change="(on) => (scopes = toggled(scopes, scope, on === true))"
                        />
                        <FieldLabel :for="`${id}-scope-${scope}`" class="font-normal">{{
                            scopeText(t, scope)
                        }}</FieldLabel>
                    </Field>
                    <FieldError>{{ errors.scopes }}</FieldError>
                </FieldSet>
                <Narrowing
                    :id="`${id}-resource`"
                    v-model:chosen="resources"
                    :legend="t('ai.tokens.resources')"
                    :all="t('ai.all_resources')"
                    :some="t('ai.tokens.chosen_resources')"
                    :options="options.resources"
                    :error="errors.resources"
                />
                <Narrowing
                    v-if="options.tenants?.length"
                    :id="`${id}-tenant`"
                    v-model:chosen="tenants"
                    :legend="t('ai.tokens.tenants')"
                    :all="t('ai.tokens.all_tenants')"
                    :some="t('ai.tokens.chosen_tenants')"
                    :options="options.tenants"
                    :error="errors.tenants"
                />
                <FieldSet :data-invalid="!!errors.expiresInDays">
                    <FieldLegend :id="`${id}-expiry`" variant="label">{{ t('ai.tokens.expiry') }}</FieldLegend>
                    <RadioGroup
                        :value="days"
                        :aria-labelledby="`${id}-expiry`"
                        class="flex flex-wrap gap-x-6 gap-y-3"
                        @value-change="(value) => (days = String(value))"
                    >
                        <RadioChoice
                            v-for="count in options.expiresInDays"
                            :id="`${id}-days-${count}`"
                            :key="count"
                            :value="String(count)"
                            :label="t('ai.tokens.days', { count })"
                        />
                    </RadioGroup>
                    <FieldError>{{ errors.expiresInDays }}</FieldError>
                </FieldSet>
                <DialogFooter>
                    <DialogClose>
                        <template #render="{ props, children }">
                            <Button type="button" variant="outline" :disabled="pending" v-bind="props">
                                <component :is="children" />
                            </Button>
                        </template>
                        {{ t('actions.cancel') }}
                    </DialogClose>
                    <SubmitButton :pending="pending">{{ t('ai.tokens.create') }}</SubmitButton>
                </DialogFooter>
            </FieldGroup>
        </form>
    </template>
</template>
