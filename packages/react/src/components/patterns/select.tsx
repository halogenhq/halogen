import type { ComponentProps } from 'react';
import { fieldSurface } from '@/components/fields/control-state';
import { Button, type ButtonProps } from '@/components/patterns/button';
import { SelectContent as RegistryContent, SelectTrigger as RegistryTrigger } from '@/components/ui/select';
import { cn } from '@/lib/cn';

// A select's trigger on the field's surface, at the density's height.
export function SelectTrigger({ className, ...props }: ComponentProps<typeof RegistryTrigger>) {
    return (
        <RegistryTrigger
            className={cn('data-[size=default]:h-control data-[size=sm]:h-control-sm', fieldSurface, className)}
            {...props}
        />
    );
}

// The options sit in one inset with or without a group.
export function SelectContent({ className, ...props }: ComponentProps<typeof RegistryContent>) {
    return <RegistryContent className={cn('p-1', className)} {...props} />;
}

// A button that opens a list, a tree or a grid of its own and shows what it holds, drawn as a select is.
export function SelectButton({ className, ...props }: ButtonProps) {
    return (
        <Button
            variant="outline"
            className={cn('w-full justify-between border-input font-normal dark:border-input', fieldSurface, className)}
            {...props}
        />
    );
}
