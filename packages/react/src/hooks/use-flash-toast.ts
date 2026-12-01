import { usePage } from '@inertiajs/react';
import { useEffect } from 'react';
import { toast } from 'sonner';

export function useFlashToast() {
    const { flash } = usePage();

    useEffect(() => {
        if (flash.toast) toast[flash.toast.type](flash.toast.message);
    }, [flash]);
}
