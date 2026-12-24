// What `svelte-check` proves of a section: its title names the toggle that collapses it, so one without a title can't collapse.
import type { SectionProps } from './section.svelte';

type IsSection<T extends SectionProps> = T;

export type Collapsible = IsSection<{ title: string; collapsible: true }>;

export type Untitled = IsSection<{ description: string }>;

// @ts-expect-error A collapsible section's toggle would have no name.
export type UntitledCollapsible = IsSection<{ collapsible: true }>;
