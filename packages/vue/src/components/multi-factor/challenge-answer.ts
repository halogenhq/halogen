import { router, useForm } from '@inertiajs/vue3';

export type ChallengeAnswer = { password?: string; provider?: string; code?: string; recovery_code?: string };

// The button that answers, which the page draws under the field and the dialog in its footer.
export type ChallengeButton = {
    label: string;
    props: { type?: 'button'; form?: string; pending?: boolean; onClick?: () => void };
};

// The answers of a page, which a right one leaves.
export function useChallengeVisit(url: () => string) {
    const form = useForm<ChallengeAnswer>({});
    const send = (answer: ChallengeAnswer, onError: () => void) =>
        void form.transform(() => answer).post(url(), { onSuccess: () => router.flushAll(), onError });
    return { form, send };
}

export function resendCode(url: string | null | undefined, provider: string) {
    if (url) router.post(url, { provider }, { preserveScroll: true, preserveState: true });
}
