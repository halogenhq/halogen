import * as React from 'react';
import { cn } from 'cn';

function Table({
    className,
    containerRef,
    containerClassName,
    ...props
}: React.ComponentProps<'table'> & { containerRef?: React.Ref<HTMLDivElement>; containerClassName?: string }) {
    return (
        <div
            ref={containerRef}
            data-slot="table-container"
            className={cn('relative w-full overflow-x-auto', containerClassName)}
        >
            <table
                data-slot="table"
                className={cn('w-full caption-bottom text-sm tabular-nums', className)}
                {...props}
            />
        </div>
    );
}

function TableHeader({ className, ...props }: React.ComponentProps<'thead'>) {
    return <thead data-slot="table-header" className={cn('[&_tr]:border-b', className)} {...props} />;
}

function TableBody({ className, ...props }: React.ComponentProps<'tbody'>) {
    return <tbody data-slot="table-body" className={cn('[&_tr:last-child]:border-0', className)} {...props} />;
}

function TableRow({ className, ...props }: React.ComponentProps<'tr'>) {
    return (
        <tr
            data-slot="table-row"
            className={cn(
                'border-b transition-colors duration-(--duration-fast) hover:bg-inset/70 has-aria-expanded:bg-inset/70 data-[state=selected]:bg-primary-subtle',
                className,
            )}
            {...props}
        />
    );
}

function TableHead({ className, ...props }: React.ComponentProps<'th'>) {
    return (
        <th
            data-slot="table-head"
            className={cn(
                'h-9 px-3 text-left align-middle text-xs font-medium whitespace-nowrap text-muted-foreground [&:has([role=checkbox])]:pe-0',
                className,
            )}
            {...props}
        />
    );
}

function TableCell({ className, ...props }: React.ComponentProps<'td'>) {
    return (
        <td
            data-slot="table-cell"
            className={cn(
                'h-(--row-h) px-3 py-2 align-middle whitespace-nowrap [&:has([role=checkbox])]:pe-0',
                className,
            )}
            {...props}
        />
    );
}

export { Table, TableHeader, TableBody, TableHead, TableRow, TableCell };
