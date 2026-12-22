import type { ComponentProps } from 'react';
import { Button, type ButtonProps } from '@/components/patterns/button';
import { AlertDialogCancel as RegistryAlertDialogCancel } from '@/components/ui/alert-dialog';

// An alert dialog's two answers as the panel's buttons. They sit apart from `Button`, whose pages load no dialog.
export function AlertDialogAction(props: ButtonProps) {
    return <Button data-slot="alert-dialog-action" {...props} />;
}

export function AlertDialogCancel(props: Omit<ComponentProps<typeof RegistryAlertDialogCancel>, 'variant' | 'size'>) {
    return <RegistryAlertDialogCancel render={<Button variant="outline" />} {...props} />;
}
