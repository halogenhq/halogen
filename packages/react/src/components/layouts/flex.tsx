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

// The room that a growing component takes in the row.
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

// The theme's `--aside-width` in the row.
const asides: Record<From, string> = {
    default: 'w-80 shrink-0',
    xs: '@xs:w-80 @xs:shrink-0',
    sm: '@sm:w-80 @sm:shrink-0',
    md: '@md:w-80 @md:shrink-0',
    lg: '@lg:w-80 @lg:shrink-0',
    xl: '@xl:w-80 @xl:shrink-0',
    '2xl': '@2xl:w-80 @2xl:shrink-0',
    '3xl': '@3xl:w-80 @3xl:shrink-0',
    '4xl': '@4xl:w-80 @4xl:shrink-0',
    '5xl': '@5xl:w-80 @5xl:shrink-0',
    '6xl': '@6xl:w-80 @6xl:shrink-0',
    '7xl': '@7xl:w-80 @7xl:shrink-0',
};

// A group's components, in a column of their own in the row. While the row stacks, they join its column, so that their
// orders place them among every component of it.
const columns: Record<From, string> = {
    default: 'flex flex-col gap-5',
    xs: 'contents @xs:flex @xs:flex-col @xs:gap-5',
    sm: 'contents @sm:flex @sm:flex-col @sm:gap-5',
    md: 'contents @md:flex @md:flex-col @md:gap-5',
    lg: 'contents @lg:flex @lg:flex-col @lg:gap-5',
    xl: 'contents @xl:flex @xl:flex-col @xl:gap-5',
    '2xl': 'contents @2xl:flex @2xl:flex-col @2xl:gap-5',
    '3xl': 'contents @3xl:flex @3xl:flex-col @3xl:gap-5',
    '4xl': 'contents @4xl:flex @4xl:flex-col @4xl:gap-5',
    '5xl': 'contents @5xl:flex @5xl:flex-col @5xl:gap-5',
    '6xl': 'contents @6xl:flex @6xl:flex-col @6xl:gap-5',
    '7xl': 'contents @7xl:flex @7xl:flex-col @7xl:gap-5',
};

// A row once its own container is as wide as its `from` size, or always without one, so that a main column and an aside
// sit side by side only where the region holds both.
export function FlexLayout({ component, className, ...props }: ComponentProps<'div'> & { component: Flex }) {
    return (
        <div data-slot="flex-container" className="@container">
            <div
                data-slot="flex"
                className={cn(
                    'flex flex-col gap-5 max-sm:has-data-halogen-card:gap-3',
                    rows[component.from ?? 'default'],
                    className,
                )}
                {...props}
            />
        </div>
    );
}

// A component whose `grow` is `false` keeps the aside's width, and the others share the room that is left.
export function flexItem(flex: Flex, component: { grow?: boolean | null }) {
    return component.grow === false ? asides[flex.from ?? 'default'] : growers[flex.from ?? 'default'];
}

export function flexColumn(flex: Flex) {
    return columns[flex.from ?? 'default'];
}
