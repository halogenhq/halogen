import type { FormField } from '@halogenhq/core';
import type { FormContext } from './context';

// Fused fields keep their labels for screen readers alone.
export function inGroup<C extends FormField>(component: C, context: FormContext): C {
    return context.fused ? { ...component, hiddenLabel: true } : component;
}

// Core's `inline-label` puts the label beside the control once the field's grid is `sm` wide.
export function inlineLabel(component: FormField, context: FormContext) {
    return component.inlineLabel || context.inlineLabel ? 'inline-label' : undefined;
}
