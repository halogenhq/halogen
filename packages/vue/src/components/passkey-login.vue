<script setup lang="ts">
import { requestJson } from '@halogenhq/core';
import { getPasskey, isConditionalMediationAvailable } from '@halogenhq/core/multi-factor-authentication';
import { router } from '@inertiajs/vue3';
import { FingerprintIcon } from '@lucide/vue';
import { onBeforeUnmount, onMounted, ref } from 'vue';
import SubmitButton from '@/components/submit-button.vue';
import { FieldError } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';

type Options = { publicKey: PublicKeyCredentialRequestOptionsJSON };

// Each login is a ceremony of its own, whose options the server answers once. The login field's autofill waits for a
// passkey from the page's start, and a click on the button stops it for a ceremony of the button's own; a failed or
// cancelled one starts the autofill's again.
const { url, remembers, hasField } = defineProps<{
    url: string;
    // Whether the login form's box to stay logged in is ticked.
    remembers: () => boolean;
    // Whether the page has the login field, whose autofill offers the passkeys.
    hasField: boolean;
}>();
const t = useTranslator();
const pending = ref(false);
const error = ref<string>();
let waiting: AbortController | undefined;

function begin(): AbortSignal {
    waiting?.abort();
    waiting = new AbortController();
    return waiting.signal;
}

async function ceremony(signal: AbortSignal, mediation?: CredentialMediationRequirement) {
    // Core's request rather than the panel's JSON helper, whose chunk the login page loads none of.
    const options = await requestJson<Options>({ method: 'get', url, signal }).catch(() => null);
    return options && getPasskey(options, { mediation, signal });
}

function submit(credential: string) {
    pending.value = true;
    router.post(
        url,
        { credential, remember: remembers() },
        {
            onSuccess: () => router.flushAll(),
            onError: (errors) => {
                error.value = errors.credential;
                void autofill();
            },
            onFinish: () => (pending.value = false),
        },
    );
}

async function autofill() {
    const signal = begin();
    if (!hasField || !(await isConditionalMediationAvailable()) || signal.aborted) return;
    const credential = await ceremony(signal, 'conditional');
    if (credential && !signal.aborted) submit(credential);
}

async function confirm() {
    const signal = begin();
    error.value = undefined;
    pending.value = true;
    const credential = await ceremony(signal);
    if (credential) return submit(credential);
    pending.value = false;
    // The page has gone.
    if (signal.aborted) return;
    error.value = t('auth.multi_factor.passkey.failed');
    void autofill();
}

onMounted(autofill);
onBeforeUnmount(() => waiting?.abort());
</script>

<template>
    <SubmitButton variant="outline" :pending="pending" class="w-full" @click="confirm">
        <FingerprintIcon aria-hidden="true" />
        {{ t('auth.login.passkey.action') }}
    </SubmitButton>
    <FieldError>{{ error }}</FieldError>
</template>
