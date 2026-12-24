import { resetLayoutProps, setLayoutProps } from '@inertiajs/vue3';
import { ref, watchPostEffect, type Ref } from 'vue';
import { useTranslator } from '@/lib/i18n';

// Whether a challenge takes a recovery code in place of the factor's code. While it does, the page's description asks
// for one in place of the factor's instruction.
export function useRecoveryCode(): Ref<boolean> {
    const t = useTranslator();
    const recovery = ref(false);
    watchPostEffect((onCleanup) => {
        if (!recovery.value) return;
        setLayoutProps({ description: t('auth.multi_factor.challenge.recovery') });
        onCleanup(() => resetLayoutProps());
    });
    return recovery;
}
