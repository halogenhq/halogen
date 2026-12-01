import { router } from '@inertiajs/react';
import { useEffect } from 'react';
import { toast } from 'sonner';

export function useFlashToast(): void {
    useEffect(
        () =>
            router.on('flash', (event) => {
                const data = event.detail.flash.toast;
                if (data) toast[data.type](data.message);
            }),
        [],
    );
}
