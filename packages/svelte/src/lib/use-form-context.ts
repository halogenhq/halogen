import { hostForm, type FormStore, type HostForm } from '@halogenhq/core';
import { getContext, setContext } from 'svelte';

const HOST_FORM = Symbol('halogen-host-form');

export function provideHostForm(store: FormStore): void {
    setContext(HOST_FORM, hostForm(store));
}

// The form around a host's component, or that of the item around it in a list field. `undefined` outside a form.
export function useFormContext(): HostForm | undefined {
    return getContext<HostForm | undefined>(HOST_FORM);
}
