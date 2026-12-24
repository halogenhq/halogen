import type { CustomPage } from '@/lib/registry';

const layouts = new Map<string, CustomPage['layout']>();

export const setHostLayout = (name: string, layout: CustomPage['layout']) => void layouts.set(name, layout);

// The `layout` that a host's page exports.
export const hostLayout = (name: string) => layouts.get(name);
