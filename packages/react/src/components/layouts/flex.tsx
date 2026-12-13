import type { ContainerSize, Flex } from '@halogenhq/core';
import type { ComponentProps } from 'react';
import { cn } from '@/lib/cn';

type From = ContainerSize | 'default';

// Whole class names, so that Tailwind finds them.
const rows: Record<From, string> = {
    default: 'flex-row items-start',
    xs: '@xs:flex-row @xs:items-start',
    sm: '@sm:flex-row @sm:items-start',
    md: '@md:flex-row @md:items-start',
    lg: '@lg:flex-row @lg:items-start',
    xl: '@xl:flex-row @xl:items-start',
    '2xl': '@2xl:flex-row @2xl:items-start',
    '3xl': '@3xl:flex-row @3xl:items-start',
    '4xl': '@4xl:flex-row @4xl:items-start',
    '5xl': '@5xl:flex-row @5xl:items-start',
    '6xl': '@6xl:flex-row @6xl:items-start',
    '7xl': '@7xl:flex-row @7xl:items-start',
};

/** The room that a growing component takes in the row. */
const growers: Record<From, string> = {
    default: 'min-w-0 flex-1',
    xs: 'min-w-0 @xs:flex-1',
    sm: 'min-w-0 @sm:flex-1',
    md: 'min-w-0 @md:flex-1',
    lg: 'min-w-0 @lg:flex-1',
    xl: 'min-w-0 @xl:flex-1',
    '2xl': 'min-w-0 @2xl:flex-1',
    '3xl': 'min-w-0 @3xl:flex-1',
    '4xl': 'min-w-0 @4xl:flex-1',
    '5xl': 'min-w-0 @5xl:flex-1',
    '6xl': 'min-w-0 @6xl:flex-1',
    '7xl': 'min-w-0 @7xl:flex-1',
};

/** The aside's width in the row: the theme's `--aside-width`. */
const asides: Record<From, string> = {
    default: 'w-aside shrink-0',
    xs: '@xs:w-aside @xs:shrink-0',
    sm: '@sm:w-aside @sm:shrink-0',
    md: '@md:w-aside @md:shrink-0',
    lg: '@lg:w-aside @lg:shrink-0',
    xl: '@xl:w-aside @xl:shrink-0',
    '2xl': '@2xl:w-aside @2xl:shrink-0',
    '3xl': '@3xl:w-aside @3xl:shrink-0',
    '4xl': '@4xl:w-aside @4xl:shrink-0',
    '5xl': '@5xl:w-aside @5xl:shrink-0',
    '6xl': '@6xl:w-aside @6xl:shrink-0',
    '7xl': '@7xl:w-aside @7xl:shrink-0',
};

/**
 * The row of a `Flex`: its components under one another, and in a row once its own container is as wide as its `from`
 * size, or always without one, so that a main column and an aside sit side by side only where the region holds both.
 */
export function FlexLayout({ component, className, ...props }: ComponentProps<'div'> & { component: Flex }) {
    return (
        <div data-slot="flex-container" className="@container">
            <div
                data-slot="flex"
                className={cn('flex flex-col gap-sections', rows[component.from ?? 'default'], className)}
                {...props}
            />
        </div>
    );
}

/**
 * The class of a component in the row of `flex`: one whose `grow` is `false` keeps the aside's width there, and the
 * others share the room that is left.
 */
export function flexItem(flex: Flex, component: { grow?: boolean | null }) {
    return component.grow === false ? asides[flex.from ?? 'default'] : growers[flex.from ?? 'default'];
}
