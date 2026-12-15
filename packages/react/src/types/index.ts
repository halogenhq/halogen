import type { LayoutProps as PageLayoutProps } from '@halogenhq/core';
import type { ComponentType, ReactNode } from 'react';

// What a page passes to its persistent layout through its `layout` property, with its header actions as nodes.
export type LayoutProps = PageLayoutProps<ReactNode>;

// What a page's `layout` returns: the layout that the page imports, so that one request chain loads both, and its props.
export type PageLayout = [layout: ComponentType<LayoutProps & { children: ReactNode }>, props: LayoutProps];
