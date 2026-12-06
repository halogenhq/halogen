import type { Translator } from '@halogenhq/core';
import { toast } from '@/lib/toast';

/** Copies `text` to the clipboard, and says whether it did. */
export async function copyText(text: string, t: Translator) {
    try {
        await navigator.clipboard.writeText(text);
        void toast({ status: 'success', title: t('table.copied') });
    } catch {
        void toast({ status: 'danger', title: t('table.copy_failed') });
    }
}
