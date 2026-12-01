import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import type { Toast } from '../types';

export default function Toaster() {
    const { flash } = usePage();
    const [toast, setToast] = useState<Toast | undefined>(flash.toast);

    useEffect(() => {
        setToast(flash.toast);
        if (!flash.toast) return;
        const timer = setTimeout(() => setToast(undefined), 4000);
        return () => clearTimeout(timer);
    }, [flash]);

    if (!toast) return null;
    const tone = toast.type === 'success' ? 'border-emerald-200 bg-emerald-50 text-emerald-800' : 'border-red-200 bg-red-50 text-red-800';
    return (
        <div role="status" className={`fixed right-6 bottom-6 z-50 rounded-lg border px-4 py-3 text-sm shadow-sm ${tone}`}>
            {toast.message}
        </div>
    );
}
