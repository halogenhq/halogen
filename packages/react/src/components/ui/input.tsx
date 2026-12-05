import * as React from 'react';
import { Input as InputPrimitive } from '@base-ui/react/input';
import { cn } from 'cn';

function Input({ className, type, ...props }: React.ComponentProps<'input'>) {
    return (
        <InputPrimitive
            type={type}
            data-slot="input"
            className={cn(
                'h-(--control-h) w-full min-w-0 rounded-lg border border-input-border bg-input px-2.5 py-1 text-sm transition-[color,border-color,box-shadow] duration-(--duration-fast) outline-none file:inline-flex file:h-6 file:border-0 file:bg-transparent file:text-sm file:font-medium file:text-foreground placeholder:text-muted-foreground pointer-coarse:text-base hover:border-border-strong focus-visible:border-ring focus-visible:ring-1 focus-visible:ring-ring aria-invalid:border-danger aria-invalid:focus-visible:ring-danger disabled:pointer-events-none disabled:cursor-not-allowed disabled:border-border disabled:bg-inset disabled:text-muted-foreground',
                className,
            )}
            {...props}
        />
    );
}

export { Input };
