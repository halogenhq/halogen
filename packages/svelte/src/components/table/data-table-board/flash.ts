import type { Flash } from '@halogenhq/core';

// The save's own toast says it in place of the record's name. One in the host's words stays as it is, beside another.
export function tellLeft(flash: Flash, label: string, body: string) {
    const toasts = flash.toasts ?? [];
    if (toasts.some(({ status }) => status === 'danger')) return;
    const own = toasts.find((toast) => toast.body === label);
    flash.toasts = own
        ? toasts.map((toast) => (toast === own ? { ...own, body } : toast))
        : [...toasts, { status: 'info', title: body }];
}
