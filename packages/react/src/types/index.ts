import type { LayoutProps as PageLayoutProps } from '@halogenhq/core';
import type { ReactNode } from 'react';

/** What a page passes to its persistent layout through its `layout` property, with its header actions as nodes. */
export type LayoutProps = PageLayoutProps<ReactNode>;
