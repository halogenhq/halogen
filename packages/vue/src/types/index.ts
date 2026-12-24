import type { LayoutProps as PageLayoutProps } from '@halogenhq/core';
import type { VNode } from 'vue';

// What a page passes to its persistent layout through its `layout` option, with its header actions as nodes.
export type LayoutProps = PageLayoutProps<VNode>;
