import { hasError, shownComponents, type BuiltinComponent, type Component } from '@halogenhq/core';
import { fieldNames, isHidden } from '@halogenhq/core/form-layout';
import { untrack } from 'svelte';
import type { FormContext } from '@/components/form/form-field';
import { useFormSelector } from '@/lib/use-form-store.svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

export type TabComponent = Extract<BuiltinComponent, { component: 'Tab' }>;
export type StepComponent = Extract<BuiltinComponent, { component: 'Step' }>;

export const isTab = (component: Component): component is TabComponent => component.component === 'Tab';
export const isStep = (component: Component): component is StepComponent => component.component === 'Step';

export type FormPart<Part> = { part: Part; fields: string[]; errors: number };

// The tabs or the steps that show, each with its fields' names and how many of them have an error.
export function useFormParts<Part extends TabComponent | StepComponent>(
    children: () => Component[],
    isPart: (component: Component) => component is Part,
    context: () => FormContext,
): Current<FormPart<Part>[]> {
    const { store } = untrack(context);
    const parts = $derived.by(() => {
        const { operation } = context();
        return shownComponents(children(), operation)
            .filter(isPart)
            .map((part) => ({ part, fields: fieldNames(part.children, operation) }));
    });
    const hidden = useFormSelector(store, () => parts.map(({ part }) => isHidden(part, store, context().operation)));
    const errors = useFormSelector(store, (form) =>
        parts.map(({ fields }) => fields.filter((name) => hasError(form.errors, name)).length),
    );
    const shown = $derived(
        parts
            .map((part, index) => ({ ...part, errors: errors.current[index] }))
            .filter((_, index) => !hidden.current[index]),
    );
    return {
        get current() {
            return shown;
        },
    };
}
