import type { FormStore, Operation, Step, Wizard } from '@halogenhq/core';
import type { Snippet } from 'svelte';

export type WizardProps = {
    component: Wizard;
    // On the View page, a wizard shows its steps under one another.
    operation: Operation;
    // `fields` names the step's fields, and `errors` counts those with one.
    steps: { step: Step; fields: string[]; errors: number }[];
    step: Snippet<[Step]>;
    validate: FormStore['validate'];
    // `validate` waits for the server.
    validating: boolean;
    // The form's save waits for the server.
    processing: boolean;
};
