import type { LayoutProps as PageLayoutProps } from '@halogenhq/core';
import type { Component, VNode } from 'vue';

// What a page passes to its persistent layout through its `layout` option, with its header actions as nodes.
export type LayoutProps = PageLayoutProps<VNode>;

// What a page's `layout` returns: the layout that the page imports, so that one request chain loads both, and its props.
export type PageLayout = [layout: Component, props: LayoutProps];
