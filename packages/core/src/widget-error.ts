import type { WidgetFailure } from './contract.gen';
import { isObject } from './json';

// The error that a widget's prop holds in place of its data, in an application that runs in debug mode.
/** @internal */
export const widgetError = (data: unknown): string | undefined =>
    isObject(data) && typeof data.widgetError === 'string' ? (data as unknown as WidgetFailure).widgetError : undefined;
