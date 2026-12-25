import { hasError, shownComponents, type BuiltinComponent, type Component } from '@halogenhq/core';
import { fieldNames, isHidden } from '@halogenhq/core/form-layout';
import { computed } from 'vue';
import type { FormContext } from '@/components/form/form-field';
import { useFormSelector } from '@/lib/use-form-store';

export type TabComponent = Extract<BuiltinComponent, { component: 'Tab' }>;
export type StepComponent = Extract<BuiltinComponent, { component: 'Step' }>;

export const isTab = (component: Component): component is TabComponent => component.component === 'Tab';
export const isStep = (component: Component): component is StepComponent => component.component === 'Step';

// The tabs or the steps that show, each with its fields' names and how many of them have an error.
export function useFormParts<Part extends TabComponent | StepComponent>(
    children: () => Component[],
    isPart: (component: Component) => component is Part,
    context: () => FormContext,
) {
    const { store } = context();
    const parts = computed(() => {
        const { operation } = context();
        return shownComponents(children(), operation)
            .filter(isPart)
            .map((part) => ({ part, fields: fieldNames(part.children, operation) }));
    });
    const hidden = useFormSelector(store, (_, shown) =>
        parts.value.map(({ part }) => isHidden(part, shown, context().operation)),
    );
    const errors = useFormSelector(store, (form) =>
        parts.value.map(({ fields }) => fields.filter((name) => hasError(form.errors, name)).length),
    );
    return computed(() =>
        parts.value
            .map((part, index) => ({ ...part, errors: errors.value[index] }))
            .filter((_, index) => !hidden.value[index]),
    );
}
