import { isBuiltin, isLayout, type Component } from '@halogenhq/core';
import { createContext, type ReactNode } from 'react';

// The wizard shows the form's `submit` buttons on its last step, in place of "Next", and its `cancel` button on every
// step. A form that isn't the page's, such as an action's modal, sets `local`: its wizard keeps the open step to itself
// rather than in the URL.
export const WizardActions = createContext<{
    submit: (label?: string) => ReactNode;
    cancel: ReactNode;
    local?: boolean;
} | null>(null);

// Whether a wizard shows the form's buttons, inside layouts or not.
export function hasWizard(components: Component[]): boolean {
    return components.some(
        (component) =>
            isBuiltin(component) &&
            isLayout(component) &&
            (component.component === 'Wizard' || hasWizard(component.children)),
    );
}
