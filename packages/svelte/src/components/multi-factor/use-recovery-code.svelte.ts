import { resetLayoutProps, setLayoutProps } from '@inertiajs/svelte';
import { useTranslator } from '@/lib/i18n';

// Whether a challenge takes a recovery code in place of the factor's code. While it does, the page's description asks
// for one in place of the factor's instruction.
export function useRecoveryCode(): { current: boolean } {
    const t = useTranslator();
    let recovery = $state(false);
    $effect(() => {
        if (!recovery) return;
        setLayoutProps({ description: t('auth.multi_factor.challenge.recovery') });
        return () => resetLayoutProps();
    });
    return {
        get current() {
            return recovery;
        },
        set current(value) {
            recovery = value;
        },
    };
}
