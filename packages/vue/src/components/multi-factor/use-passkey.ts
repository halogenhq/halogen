import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';
import { computed, ref } from 'vue';

// The passkey's answer is the challenge's code.
export function usePasskey(options: () => unknown, onAnswer: (code: string) => void) {
    const signing = ref(false);
    const failed = ref(false);
    const isSupported = computed(() => isPasskeySupported() && !!options());

    async function sign() {
        failed.value = false;
        signing.value = true;
        const code = await getPasskey(options() as Parameters<typeof getPasskey>[0]);
        signing.value = false;
        if (code) onAnswer(code);
        else failed.value = true;
    }
    return { isSupported, signing, failed, sign };
}
