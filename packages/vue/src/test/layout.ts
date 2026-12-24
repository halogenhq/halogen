import type { Component } from 'vue';
import type { LayoutProps, PageLayout } from '@/types';

// What a page asks its layout for with these props.
export function layoutOf(page: Component, props: object): LayoutProps {
    const layout = (page as { layout: (props: object) => PageLayout | LayoutProps }).layout(props);
    return Array.isArray(layout) ? layout[1] : layout;
}
