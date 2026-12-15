import type { FormValues } from './form-values';
import type { Translator } from './i18n';

export function loginLabel(login: string, t: Translator) {
    return login === 'email'
        ? t('auth.login.fields.email')
        : login.replace(/_/g, ' ').replace(/^\w/, (c) => c.toUpperCase());
}

// What the user typed into the plain login form that the page draws before the renderer's bundle runs, so that the
// renderer's form starts from it.
export function frameDraft(data: FormData, loginField: string): FormValues {
    const draft: FormValues = {};
    for (const name of [loginField, 'password']) {
        const value = data.get(name);
        if (typeof value === 'string' && value !== '') draft[name] = value;
    }
    if (data.has('remember')) draft.remember = true;
    return draft;
}
