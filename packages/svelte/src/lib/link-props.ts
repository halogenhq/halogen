import type { LinkComponentBaseProps } from '@inertiajs/core';
import type { Snippet } from 'svelte';

// What Inertia's `Link` takes, whose own type it doesn't export.
export type LinkProps = Partial<LinkComponentBaseProps> & {
    class?: string;
    children?: Snippet;
    [attribute: string]: unknown;
};
