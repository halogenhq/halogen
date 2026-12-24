import type { FieldProps } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';

// Core's `FieldProps`, whose callbacks are the control's events.
export type ControlProps<C> = Omit<FieldProps<C>, 'onChange' | 'onBlur'>;

export type ControlEmits = { change: [value: FormDataConvertible]; blur: [] };
