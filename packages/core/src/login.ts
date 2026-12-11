import type { FormStoreValues } from './form-store';
import type { Translator } from './i18n';

/** The label of the login field: Halogen's for `email`, or else the column's name, such as "Username". */
export function loginLabel(login: string, t: Translator) {
    return login === 'email'
        ? t('auth.login.fields.email')
        : login.replace(/_/g, ' ').replace(/^\w/, (c) => c.toUpperCase());
}

/**
 * What the user typed into the plain login form that the page draws before the renderer's bundle runs, from its
 * `data`: the login and the password as typed, and "Remember me" when it is ticked. The renderer's form starts from
 * them once it takes the plain form's place, so that nothing typed before is lost.
 */
export function frameDraft(data: FormData, loginField: string): FormStoreValues {
    const draft: FormStoreValues = {};
    for (const name of [loginField, 'password']) {
        const value = data.get(name);
        if (typeof value === 'string' && value !== '') draft[name] = value;
    }
    if (data.has('remember')) draft.remember = true;
    return draft;
}
