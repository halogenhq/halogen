import type { CellWrite } from '@halogenhq/core/table';
import type { FormDataConvertible } from '@inertiajs/core';
import { cn } from '@/lib/cn';
import { useState, type ReactNode } from 'react';

// Clears the error of the last write as it sends another.
export function useCellWrite(write: CellWrite | null | undefined) {
    const [error, setError] = useState<string>();
    const save = (value: FormDataConvertible) => {
        if (!write) return;
        setError(undefined);
        write(value, setError);
    };
    return { error, save, disabled: !write };
}

// A control that `fills` its cell takes a width that the column sets, or its own in a column that its content sizes. In
// a card, its text stands on its label's line.
export function CellControl({
    error,
    fills,
    children,
}: {
    error: string | undefined;
    fills?: boolean;
    children: ReactNode;
}) {
    return (
        <span
            className={cn(
                'inline-flex max-w-full min-h-lh min-w-0 flex-col justify-center gap-1 align-top',
                fills && 'in-[dd]:align-baseline group-[:not([data-fluid])]/cell:w-full',
            )}
        >
            {children}
            {error && (
                <span role="alert" className="text-xs text-destructive">
                    {error}
                </span>
            )}
        </span>
    );
}
