import { getPasskey, isPasskeySupported } from '@halogenhq/core/multi-factor-authentication';

// The passkey's answer is the challenge's code.
export function usePasskey(options: () => unknown, onAnswer: (code: string) => void) {
    let signing = $state(false);
    let failed = $state(false);
    return {
        get isSupported() {
            return isPasskeySupported() && !!options();
        },
        get signing() {
            return signing;
        },
        get failed() {
            return failed;
        },
        clear: () => (failed = false),
        sign: async () => {
            failed = false;
            signing = true;
            const code = await getPasskey(options() as Parameters<typeof getPasskey>[0]);
            signing = false;
            if (code) onAnswer(code);
            else failed = true;
        },
    };
}
