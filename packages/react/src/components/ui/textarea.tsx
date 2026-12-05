import * as React from 'react';
import { cn } from 'cn';

function Textarea({ className, ...props }: React.ComponentProps<'textarea'>) {
    return (
        <textarea
            data-slot="textarea"
            className={cn(
                'flex field-sizing-content min-h-16 w-full rounded-lg border border-input-border bg-input px-2.5 py-1.5 text-sm transition-[color,border-color,box-shadow] duration-(--duration-fast) outline-none placeholder:text-muted-foreground pointer-coarse:text-base hover:border-border-strong focus-visible:border-ring focus-visible:ring-1 focus-visible:ring-ring aria-invalid:border-danger aria-invalid:focus-visible:ring-danger disabled:cursor-not-allowed disabled:border-border disabled:bg-inset disabled:text-muted-foreground',
                className,
            )}
            {...props}
        />
    );
}

export { Textarea };
