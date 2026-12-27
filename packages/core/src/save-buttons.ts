import { type FormField } from './components';
import { fieldState, inLocale } from './expr';
import { translatableNames } from './form-locales';
import { resolveForm, withStateValue } from './form-patches';
import type { FormValues } from './form-values';
import { sameJson } from './json';
import type { FieldPatch, Operation, SaveButton } from './contract.gen';

// The form's values with those that the button sets in place.
export function withButtonValues(fields: FormField[], values: FormValues, button: SaveButton): FormValues {
    return Object.entries(button.values).reduce(
        (all, [name, value]) => withStateValue(fields, all, name, value) ?? all,
        values,
    );
}

// The buttons that the form shows: their conditions hold over what it submits, and they set a value that it doesn't
// hold, in fields that would each submit theirs. The server refuses any other.
export function offeredButtons(
    buttons: SaveButton[],
    fields: FormField[],
    values: FormValues,
    submitted: FormValues,
    operation: Operation,
    patches: Record<string, FieldPatch>,
    firstLocale: string,
): SaveButton[] {
    const read = inLocale(submitted, translatableNames(fields), firstLocale);
    return buttons.filter((button) => {
        if (button.hiddenOn?.includes(operation) || fieldState(button, read).hidden) return false;
        const set = withButtonValues(fields, values, button);
        const names = Object.keys(button.values);
        if (names.every((name) => sameJson(set[name], values[name]))) return false;
        const saved = resolveForm(fields, set, operation, patches, firstLocale).values;
        return names.every((name) => Object.hasOwn(saved, name));
    });
}
