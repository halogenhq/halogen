import { router } from '@inertiajs/react';
import { useEffect } from 'react';
import { toast } from 'sonner';
import type { Status } from '@/types';

const toasts: Record<Status, typeof toast.success> = {
    success: toast.success,
    warning: toast.warning,
    danger: toast.error,
    info: toast.info,
};

export function useFlashToast(): void {
    useEffect(
        () =>
            router.on('flash', (event) => {
                const notification = event.detail.flash.toast;
                if (notification) {
                    toasts[notification.status](notification.title, {
                        description: notification.body ?? undefined,
                    });
                }
            }),
        [],
    );
}
