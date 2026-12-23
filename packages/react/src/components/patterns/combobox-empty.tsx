import { ComboboxStatus } from '@ui-sdk/react/combobox';
import type { ComponentProps } from 'react';
import { ComboboxEmpty as RegistryEmpty } from '@/components/ui/combobox';
import { cn } from '@/lib/cn';

export function ComboboxEmpty({ className, ...props }: ComponentProps<typeof RegistryEmpty>) {
    return <RegistryEmpty className={cn('px-2 pt-3 pb-1', className)} {...props} />;
}

// What a list that isn't empty says under its options, as a request that failed beside those found before.
export function ComboboxNote(props: Omit<ComponentProps<typeof ComboboxStatus>, 'className'>) {
    return <ComboboxStatus {...props} className="border-t border-border px-2 py-1.5 text-xs text-muted-foreground" />;
}
