import type { Translator } from '@halogenhq/core';
import { toast } from '@/lib/toast';

// Answers whether it copied the text.
export async function copyText(text: string, t: Translator) {
    try {
        await navigator.clipboard.writeText(text);
        void toast({ status: 'success', title: t('table.copied') });
    } catch {
        void toast({ status: 'danger', title: t('table.copy_failed') });
    }
}
