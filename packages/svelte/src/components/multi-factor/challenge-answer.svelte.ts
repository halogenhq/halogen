import { router, useForm } from '@inertiajs/svelte';

export type ChallengeAnswer = { password?: string; provider?: string; code?: string; recovery_code?: string };

export type SendAnswer = (answer: ChallengeAnswer, onError: () => void) => void;

// The answers of a page, which a right one leaves.
export function useChallengeVisit(url: () => string) {
    const form = useForm<ChallengeAnswer>({});
    const send: SendAnswer = (answer, onError) =>
        void form.transform(() => answer).post(url(), { onSuccess: () => router.flushAll(), onError });
    return { form, send };
}

export function resendCode(url: string | null | undefined, provider: string) {
    if (url) router.post(url, { provider }, { preserveScroll: true, preserveState: true });
}
