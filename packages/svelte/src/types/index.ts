import type { LayoutProps as PageLayoutProps } from '@halogenhq/core';
import type { Component, Snippet } from 'svelte';

// What a page passes to its persistent layout through its `layout` option, with its header actions as a snippet.
export type LayoutProps = PageLayoutProps<Snippet>;

// What a page's `layout` returns: the layout that the page imports, so that one request chain loads both, and its props.
export type PageLayout = [layout: Component<LayoutProps & { children: Snippet }>, props: LayoutProps];

// A component's own element: the props to spread on it and the content to render inside.
export type Render = Snippet<[{ props: Record<string, unknown>; children?: Snippet }]>;

// What a prop shows where another renderer's takes a node: words alone, or a snippet.
export type Content = string | Snippet;
