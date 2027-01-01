import { isBuiltin, isRelated, type FormField } from './components';
import { fieldsRead, type Conditions } from './expr';
import { inLocaleOf, isTranslatable } from './form-locales';
import type { FormSnapshot } from './form-store';
import type { FormValues } from './form-values';
import type { Component } from './contract.gen';

// Starts the name of a field of the form around an item, once for each form out.
const OUTER = '../';

// The names, as `../title`, that the conditions of an item's components read of the forms around it, with those that the
// items in it read through it.
export function outerNames(components: Component[]): string[] {
    const names = components.flatMap((component) => {
        const { visibleWhen, hiddenWhen, requiredWhen, disabledWhen } = component as Conditions;
        const read = [visibleWhen, hiddenWhen, requiredWhen, disabledWhen].flatMap((expr) =>
            expr ? fieldsRead(expr) : [],
        );
        return [...read, ...innerNames(component)];
    });
    return [...new Set(names.filter((name) => name.startsWith(OUTER)))];
}

function innerNames(component: Component): string[] {
    const children = 'children' in component ? (component.children as Component[]) : [];
    if (!isBuiltin(component)) return outerNames(children);
    const items = component.component === 'Repeater' || isRelated(component) ? [children] : [];
    if (component.component === 'Builder') items.push(...component.blocks.map((block) => block.children));
    if (items.length === 0) return outerNames(children);
    return items.flatMap(outerNames).map((name) => name.slice(OUTER.length));
}

// What the conditions of an item in the form read under such a name: what the form submits of the field.
export function valueAround(form: FormSnapshot, name: string): FormValues[string] {
    const inner = name.slice(OUTER.length);
    const value = form.submitted[inner] ?? null;
    const field = form.fields.find((candidate) => candidate.name === inner);
    if (!field || !isTranslatable(field)) return value;
    return (inLocaleOf(value, form.locales?.available[0]?.code ?? '') ?? null) as FormValues[string];
}

// The field that a select's options depend on, which an item names in a form around it too, and its label.
/** @internal */
export function optionParent(
    form: FormSnapshot,
    name: string,
): { value: FormValues[string] | undefined; label: string | undefined } {
    if (form.around && name.startsWith(OUTER)) return optionParent(form.around, name.slice(OUTER.length));
    return { value: form.values[name], label: form.fields.find((field) => field.name === name)?.label };
}

// The currency of an amount whose field takes it from another, in a form around it too. A text that no currency's code
// has the shape of is none.
/** @internal */
export function liveCurrency(form: FormSnapshot, field: FormField): string | undefined {
    if (!isBuiltin(field) || field.component !== 'TextInput' || !field.currencyFrom) return undefined;
    const { value } = optionParent(form, field.currencyFrom);
    return typeof value === 'string' && /^[a-z]{3}$/i.test(value) ? value.toUpperCase() : undefined;
}
