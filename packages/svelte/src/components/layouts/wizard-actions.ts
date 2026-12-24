import { isBuiltin, isLayout, type Component } from '@halogenhq/core';
import type { Snippet } from 'svelte';

export const WIZARD_ACTIONS = Symbol('halogen-wizard-actions');

// The wizard shows the form's `submit` buttons on its last step, in place of "Next", and its `cancel` button on every
// step. A form that isn't the page's, such as an action's modal, sets `local`: its wizard keeps the open step to itself
// rather than in the URL, and draws its buttons in the modal's `footer` once that is there.
export type WizardActions = {
    submit: Snippet<[label?: string]>;
    cancel: Snippet;
    local?: boolean;
    readonly footer?: HTMLElement | null;
};

// A modal's footer that its wizard fills: Cancel, Back, then Next, or the reverse as they stack on a phone.
export const MODAL_FOOTER = 'flex w-full flex-col-reverse gap-2 sm:flex-row sm:flex-wrap sm:justify-end';

// Whether a wizard shows the form's buttons, inside layouts or not.
export function hasWizard(components: Component[]): boolean {
    return components.some(
        (component) =>
            isBuiltin(component) &&
            isLayout(component) &&
            (component.component === 'Wizard' || hasWizard(component.children)),
    );
}
