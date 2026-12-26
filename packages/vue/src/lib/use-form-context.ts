import { hostForm, type FormStore, type HostForm } from '@halogenhq/core';
import { inject, provide, type InjectionKey } from 'vue';

const HOST_FORM: InjectionKey<HostForm> = Symbol('halogen-host-form');

export function provideHostForm(store: FormStore): void {
    provide(HOST_FORM, hostForm(store));
}

// The form around a host's component, or that of the item around it in a list field. `undefined` outside a form.
export function useFormContext(): HostForm | undefined {
    return inject(HOST_FORM, undefined);
}
