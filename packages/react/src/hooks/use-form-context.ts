import { hostForm, type FormStore, type HostForm } from '@halogenhq/core';
import { createContext, use } from 'react';

const HostFormContext = createContext<FormStore | null>(null);

export const HostFormProvider = HostFormContext.Provider;

// The form around a host's component, or that of the item around it in a list field. `undefined` outside a form.
export function useFormContext(): HostForm | undefined {
    const store = use(HostFormContext);
    return store ? hostForm(store) : undefined;
}
