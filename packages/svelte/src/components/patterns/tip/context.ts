import type { PopoverController } from '@ui-sdk/svelte/popover';
import type { TooltipController } from '@ui-sdk/svelte/tooltip';
import type { Content } from '@/types';

export const SHARED_TIPS = Symbol('halogen-shared-tips');

// The trigger that opens the shared tooltip or popover gives it what it shows.
export type SharedTipControllers = { tip: TooltipController<Content>; reason: PopoverController<string> };

// As long as a tooltip's delay, in milliseconds.
export const REASON_DELAY = 600;
