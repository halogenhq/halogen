import type { PopoverController } from '@ui-sdk/vue/popover';
import type { TooltipController } from '@ui-sdk/vue/tooltip';
import type { FunctionalComponent, InjectionKey } from 'vue';

// What a shared tooltip shows, which the trigger that opened it draws.
export type TipText = () => unknown;

export const SHARED_TIPS: InjectionKey<{ tip: TooltipController<TipText>; reason: PopoverController<string> }> =
    Symbol('halogen-shared-tips');

export const DrawnText: FunctionalComponent<{ of?: TipText }> = ({ of }) => of?.() as never;
DrawnText.props = ['of'];

// As long as a tooltip's delay, in milliseconds.
export const REASON_DELAY = 600;
