import {
    isBuiltin,
    isContent,
    isCustomEntry,
    isCustomLayout,
    isEntry,
    isLayout,
    placement,
    shownComponents,
    type ColumnSpan,
    type Component,
    type Operation,
    type ResponsiveCount,
} from '@halogenhq/core';
import { gridColumns, gridItem, type PerSize } from '@halogenhq/core/grid';
import type { CSSProperties } from 'react';
import { ENTRY_LABEL } from '@/components/entries/entry-label';
import { GridLayout } from '@/components/fields/grid';
import { FieldDescription } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';

type Props = {
    components: Component[];
    operation: Operation;
    columns?: ResponsiveCount;
};

// The form or the infolist of a modal whose record is on its way: its labels, over the room that each value takes, so
// that the modal hardly changes its height as the record arrives. What a condition shows waits for the record.
export function FormSkeleton({ components, operation, columns = {} }: Props) {
    return (
        <div aria-hidden="true">
            <Fields components={components} operation={operation} columns={gridColumns(columns)} fallback="full" />
        </div>
    );
}

type FieldsProps = {
    components: Component[];
    operation: Operation;
    columns: PerSize<number>;
    fallback: ColumnSpan;
};

function Fields({ components, operation, columns, fallback }: FieldsProps) {
    return (
        <GridLayout columns={columns}>
            {shownComponents(components, operation).map((component, index) => {
                if ('visibleWhen' in component || 'hiddenWhen' in component || component.component === 'Hidden') {
                    return null;
                }
                const { className, style } = gridItem(
                    columns,
                    isBuiltin(component) ? placement(component) : component,
                    fallback,
                );
                return (
                    <div key={index} className={cn('min-w-0', className)} style={style as CSSProperties}>
                        <Item component={component} operation={operation} columns={columns} />
                    </div>
                );
            })}
        </GridLayout>
    );
}

function Item({
    component,
    operation,
    columns,
}: Omit<FieldsProps, 'components' | 'fallback'> & { component: Component }) {
    if (isCustomLayout(component)) {
        return (
            <Fields components={component.children} operation={operation} columns={gridColumns({})} fallback="full" />
        );
    }
    if (isBuiltin(component) && isLayout(component)) {
        // The first tab, or the first step, is the one that opens.
        const pages = component.component === 'Tabs' || component.component === 'Wizard';
        const own = 'columns' in component ? component.columns : undefined;
        return (
            <div className="flex flex-col gap-field">
                {(pages || component.component === 'Section') && <Skeleton className="h-5 w-1/3" />}
                <Fields
                    components={pages ? component.children.slice(0, 1) : component.children}
                    operation={operation}
                    columns={own ? gridColumns(own) : columns}
                    fallback={own ? 1 : 'full'}
                />
            </div>
        );
    }
    if (isBuiltin(component) && isContent(component)) return <Skeleton className="h-5 w-3/4" />;
    const { label, hiddenLabel, helperText } = component as {
        label: string;
        hiddenLabel?: boolean;
        helperText?: string;
    };
    const isOwnEntry = isCustomEntry(component) || (isBuiltin(component) && isEntry(component));
    // A read-only form shows each field's value as an entry does, without its helper text.
    const isValue = operation === 'view' || isOwnEntry;
    if (!isValue && (component.component === 'Checkbox' || component.component === 'Toggle')) {
        return (
            <div className="flex min-h-5 items-center gap-2 text-sm font-medium">
                <Skeleton className="size-4" />
                {label}
            </div>
        );
    }
    return (
        <div className={cn('flex flex-col', isValue ? 'gap-1' : 'gap-2')}>
            {!hiddenLabel && (
                <span className={isValue ? ENTRY_LABEL : 'min-h-5 text-sm leading-snug font-medium'}>{label}</span>
            )}
            {isValue ? <Skeleton className="h-5 w-3/4" /> : <Control component={component} />}
            {helperText && (isOwnEntry || !isValue) && <FieldDescription>{helperText}</FieldDescription>}
        </div>
    );
}

function Control({ component }: { component: Component }) {
    if (!isBuiltin(component)) return <Skeleton className="h-control" />;
    switch (component.component) {
        case 'Textarea':
            return (
                <Skeleton
                    className="text-base md:text-sm"
                    style={{ height: `calc(${component.rows ?? 4}lh + 1rem + 2px)` }}
                />
            );
        case 'RichEditor':
        case 'MarkdownEditor':
        case 'CodeEditor':
            return <Skeleton className="h-50" />;
        case 'FileUpload':
        case 'Repeater':
        case 'Builder':
        case 'KeyValue':
            return <Skeleton className="h-24" />;
        default:
            return <Skeleton className="h-control" />;
    }
}
