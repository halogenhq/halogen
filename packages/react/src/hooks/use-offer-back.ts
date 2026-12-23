import { useEffect, useId, useLayoutEffect, useRef } from 'react';
import { useTranslator } from '@/lib/i18n';
import { dismissToast, toast } from '@/lib/toast';

// Offers what a list lost in a toast, for as long as the list shows.
export function useOfferBack<T>(restore: (index: number, item: T) => void) {
    const t = useTranslator();
    const id = useId();
    const latest = useRef(restore);
    const toasts = useRef<string[]>([]);
    useLayoutEffect(() => {
        latest.current = restore;
    });
    useEffect(() => {
        const shown = toasts.current;
        return () => shown.forEach((toast) => void dismissToast(toast));
    }, []);
    return (index: number, item: T, label: string) => {
        const key = `${id}-${toasts.current.length}`;
        toasts.current.push(key);
        void toast({
            id: key,
            status: 'info',
            title: t('forms.fields.repeater.deleted', { label }),
            button: { label: t('actions.undo.label'), onClick: () => latest.current(index, item) },
        });
    };
}
