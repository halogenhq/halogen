import { onDestroy } from 'svelte';
import { useTranslator } from '@/lib/i18n';
import { dismissToast, toast } from '@/lib/toast';

// Offers what a list lost in a toast, for as long as the list shows.
// `id` is the component's own, from `$props.id()`.
export function useOfferBack<T>(id: string, restore: (index: number, item: T) => void) {
    const t = useTranslator();
    const shown: string[] = [];
    onDestroy(() => shown.forEach((toast) => void dismissToast(toast)));
    return (index: number, item: T, label: string) => {
        const key = `${id}-${shown.length}`;
        shown.push(key);
        void toast({
            id: key,
            status: 'info',
            title: t('forms.fields.repeater.deleted', { label }),
            button: { label: t('actions.undo.label'), onClick: () => restore(index, item) },
        });
    };
}
