import type { Translator } from '@/lib/i18n';

/** The label of the login field: Halogen's for `email`, or else the column's name, such as "Username". */
export function loginLabel(login: string, t: Translator) {
    return login === 'email'
        ? t('auth.login.fields.email')
        : login.replace(/_/g, ' ').replace(/^\w/, (c) => c.toUpperCase());
}
