import type { LayoutProps as PageLayoutProps } from '@halogenhq/core';
import type { Snippet } from 'svelte';

// What a page passes to its persistent layout through its `layout` option, with its header actions as a snippet.
export type LayoutProps = PageLayoutProps<Snippet>;

// A component's own element: the props to spread on it and the content to render inside.
export type Render = Snippet<[{ props: Record<string, unknown>; children?: Snippet }]>;

// What a prop shows where another renderer's takes a node: words alone, or a snippet.
export type Content = string | Snippet;
