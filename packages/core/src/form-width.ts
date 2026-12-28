import { cn } from './cn';
import type { Form } from './contract.gen';
import { MAX_WIDTHS } from './width';

// The page's content width, which the form shares with the relation managers under it, or the `maxWidth` that the form
// sets, which then holds in place of the width that `pageCards` gives its cards.
export function formWidth(form: Form) {
    return cn('w-full min-w-0', form.maxWidth && ['[--form-width:none]', MAX_WIDTHS[form.maxWidth]]);
}
