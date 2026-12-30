import type { FormStore } from './form-store';
import type { FormValues } from './form-values';

// What the user typed into the plain login form that the page draws before the renderer's bundle runs, so that the
// renderer's form starts from it.
/** @internal */
export function frameDraft(data: FormData, loginField: string): FormValues {
    const draft: FormValues = {};
    for (const name of [loginField, 'password']) {
        const value = data.get(name);
        if (typeof value === 'string' && value !== '') draft[name] = value;
    }
    if (data.has('remember')) draft.remember = true;
    return draft;
}

// Wrong details are the login field's error, whichever of the two is wrong, so it goes as the password changes too. An
// empty login field keeps its own.
/** @internal */
export function clearLoginError(store: FormStore, loginField: string): () => void {
    let { password } = store.getSnapshot().values;
    return store.subscribe(() => {
        const { values, errors, fields } = store.getSnapshot();
        if (values.password === password) return;
        password = values.password;
        const field = fields.find(({ name }) => name === loginField);
        if (field && values[loginField] && errors[loginField]) store.clearErrors(loginField, field);
    });
}
