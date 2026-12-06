import type { Breakpoint, Flex } from '@halogenhq/core';
import { cn } from 'cn';
import type { ComponentProps } from 'react';

type From = Breakpoint | 'default';

// Whole class names, so that Tailwind finds them.
const rows: Record<From, string> = {
    default: 'flex-row items-start',
    sm: 'sm:flex-row sm:items-start',
    md: 'md:flex-row md:items-start',
    lg: 'lg:flex-row lg:items-start',
    xl: 'xl:flex-row xl:items-start',
};

/** The room that a growing component takes in the row. */
const growers: Record<From, string> = {
    default: 'min-w-0 flex-1',
    sm: 'min-w-0 sm:flex-1',
    md: 'min-w-0 md:flex-1',
    lg: 'min-w-0 lg:flex-1',
    xl: 'min-w-0 xl:flex-1',
};

/** The aside's width in the row: D45's 320 px. */
const asides: Record<From, string> = {
    default: 'w-80 shrink-0',
    sm: 'sm:w-80 sm:shrink-0',
    md: 'md:w-80 md:shrink-0',
    lg: 'lg:w-80 lg:shrink-0',
    xl: 'xl:w-80 xl:shrink-0',
};

/**
 * The row of a `Flex`: its components under one another, and in a row from its `from` breakpoint up, or always
 * without one.
 */
export function FlexLayout({ component, className, ...props }: ComponentProps<'div'> & { component: Flex }) {
    return (
        <div
            data-slot="flex"
            className={cn('flex flex-col gap-6', rows[component.from ?? 'default'], className)}
            {...props}
        />
    );
}

/**
 * The class of a component in the row of `flex`: one whose `grow` is `false` keeps the aside's width there, and the
 * others share the room that is left.
 */
export function flexItem(flex: Flex, component: { grow?: boolean | null }) {
    return component.grow === false ? asides[flex.from ?? 'default'] : growers[flex.from ?? 'default'];
}
