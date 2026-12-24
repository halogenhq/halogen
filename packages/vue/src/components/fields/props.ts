import type { FieldProps } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';

// The string goes first: Vue casts an empty text to `true` for a prop that names a boolean before it, or no string,
// and its compiler finds none in Inertia's type.
export type FieldValue = string | FormDataConvertible;

// Core's `FieldProps`, whose callbacks are the control's events.
export type ControlProps<C> = Omit<FieldProps<C>, 'value' | 'onChange' | 'onBlur'> & { value: FieldValue };

export type ControlEmits = { change: [value: FormDataConvertible]; blur: [] };
