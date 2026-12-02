import { formDataToObject, type FormDataConvertible } from '@inertiajs/core';
import { cn } from 'cn';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import * as checkbox from '@/components/fields/checkbox';
import * as datePicker from '@/components/fields/date-picker';
import * as dateTimePicker from '@/components/fields/date-time-picker';
import * as numberInput from '@/components/fields/number-input';
import * as radio from '@/components/fields/radio';
import * as password from '@/components/fields/password';
import * as hidden from '@/components/fields/hidden';
import * as placeholder from '@/components/fields/placeholder';
import * as select from '@/components/fields/select';
import * as textInput from '@/components/fields/text-input';
import * as textarea from '@/components/fields/textarea';
import * as toggle from '@/components/fields/toggle';
import { resolveFields, type FieldState } from '@/lib/expr';
import {
    isBuiltin,
    type AnyComponent,
    type BuiltinComponent,
    type FieldProps,
    type Operation,
    type ResourceRecord,
} from '@/types';

type Props = {
    components: AnyComponent[];
    operation: Operation;
    record?: ResourceRecord;
    errors: Record<string, string>;
    /** The resource's URL, under which relationship selects search their options. */
    resourceUrl: string;
    /** The labels of the records that the record's relationship selects have chosen, by field. */
    optionLabels?: Record<string, string>;
};

type Data = Record<string, FormDataConvertible>;

const settled: FieldState = { hidden: false, required: false, disabled: false };

/**
 * Renders the form's components and evaluates their `visibleWhen`, `hiddenWhen`, `requiredWhen` and `disabledWhen`
 * as the user edits it, without a request. A conditionally hidden field stays mounted, so that it keeps its input,
 * inside a disabled `fieldset`, so that, like a disabled field, it submits nothing.
 */
export function FormRenderer({ components, operation, record, errors, resourceUrl, optionLabels = {} }: Props) {
    const grid = useRef<HTMLDivElement>(null);
    const [data, setData] = useState(() => initialData(components, operation, record));
    const { states } = useMemo(() => resolve(components, operation, data), [components, operation, data]);
    const timer = useRef<ReturnType<typeof setTimeout>>(undefined);

    const read = () => {
        if (!grid.current) return;
        const next = readInputs(grid.current);
        setData((current) => (JSON.stringify(current) === JSON.stringify(next) ? current : next));
    };
    // Base UI's selects set their hidden inputs without an event, so any interaction reads the inputs again once
    // React has rendered it. Events from popups bubble here through their portals.
    const refresh = () => {
        clearTimeout(timer.current);
        timer.current = setTimeout(read);
    };
    useLayoutEffect(read, []);
    useEffect(() => () => clearTimeout(timer.current), []);

    return (
        <div
            ref={grid}
            className="grid gap-5 sm:grid-cols-2"
            onChange={refresh}
            onClick={refresh}
            onKeyUp={refresh}
            onPointerUp={refresh}
        >
            {shownComponents(components, operation).map((component, index) => {
                if (!isBuiltin(component)) {
                    return (
                        <div key={index} className="sm:col-span-2">
                            <UnknownComponent name={component.component} />
                        </div>
                    );
                }
                const state = states.get(component.name) ?? settled;
                return (
                    <fieldset
                        key={component.name}
                        hidden={state.hidden || component.component === 'Hidden'}
                        disabled={state.hidden || state.disabled}
                        className={cn(
                            'min-w-0 [&:disabled_[data-slot=switch]]:cursor-not-allowed [&:disabled_[data-slot=switch]]:opacity-50',
                            span(component.columnSpan),
                        )}
                    >
                        <BuiltinField
                            component={onPage(component, operation, state.required)}
                            value={record ? record[component.name] : component.default}
                            error={errors[component.name]}
                            resourceUrl={resourceUrl}
                            optionLabel={optionLabels[component.name]}
                        />
                    </fieldset>
                );
            })}
        </div>
    );
}

function BuiltinField({
    component,
    value,
    error,
    resourceUrl,
    optionLabel,
}: FieldProps<BuiltinComponent> & { resourceUrl: string; optionLabel?: string }) {
    switch (component.component) {
        case 'TextInput':
            return <textInput.TextInputField component={component} value={value} error={error} />;
        case 'Textarea':
            return <textarea.TextareaField component={component} value={value} error={error} />;
        case 'Select':
            return (
                <select.SelectField
                    component={component}
                    value={value}
                    error={error}
                    optionsUrl={resourceUrl}
                    optionLabel={optionLabel}
                />
            );
        case 'Toggle':
            return <toggle.ToggleField component={component} value={value} error={error} />;
        case 'DateTimePicker':
            return <dateTimePicker.DateTimePickerField component={component} value={value} error={error} />;
        case 'NumberInput':
            return <numberInput.NumberInputField component={component} value={value} error={error} />;
        case 'Checkbox':
            return <checkbox.CheckboxField component={component} value={value} error={error} />;
        case 'Radio':
            return <radio.RadioField component={component} value={value} error={error} />;
        case 'DatePicker':
            return <datePicker.DatePickerField component={component} value={value} error={error} />;
        case 'Password':
            return <password.PasswordField component={component} value={value} error={error} />;
        case 'Hidden':
            return <hidden.HiddenField component={component} value={value} />;
        case 'Placeholder':
            return <placeholder.PlaceholderField component={component} value={value} />;
        default:
            return unreachable(component);
    }
}

/**
 * Applies each shown built-in's `transform` to the submitted data, so that the server receives JSON values, and
 * leaves out the built-ins that conditions hide or disable.
 */
export function transformFormData(components: AnyComponent[], operation: Operation, data: Data) {
    return resolve(components, operation, data).values;
}

/** The fields' states over `data`, and the values the form submits with them. */
function resolve(components: AnyComponent[], operation: Operation, data: Data) {
    const builtins = shownComponents(components, operation).filter(isBuiltin);
    return resolveFields(builtins, (excluded) => {
        const values = { ...data };
        for (const component of builtins) {
            if (excluded.has(component.name)) delete values[component.name];
            else values[component.name] = transform(component, data[component.name]);
        }
        return values;
    });
}

function transform(component: BuiltinComponent, value: FormDataConvertible) {
    switch (component.component) {
        case 'TextInput':
            return textInput.transform(component, value);
        case 'Textarea':
            return textarea.transform(component, value);
        case 'Select':
            return select.transform(component, value);
        case 'Toggle':
            return toggle.transform(component, value);
        case 'DateTimePicker':
            return dateTimePicker.transform(component, value);
        case 'NumberInput':
            return numberInput.transform(component, value);
        case 'Checkbox':
            return checkbox.transform(component, value);
        case 'Radio':
            return radio.transform(component, value);
        case 'DatePicker':
            return datePicker.transform(component, value);
        case 'Password':
            return password.transform(component, value);
        case 'Hidden':
            return hidden.transform(component, value);
        case 'Placeholder':
            return placeholder.transform();
        default:
            return unreachable(component);
    }
}

/** The values the fields start with, until the renderer reads their inputs. */
function initialData(components: AnyComponent[], operation: Operation, record?: ResourceRecord): Data {
    return Object.fromEntries(
        shownComponents(components, operation)
            .filter(isBuiltin)
            .map((component) => [
                component.name,
                (record ? record[component.name] : component.default) as FormDataConvertible,
            ]),
    );
}

/**
 * The data of the inputs under `root`, as the form would submit them if no input were disabled: a disabled field's
 * value still decides its own state, which then leaves it out.
 */
function readInputs(root: HTMLElement) {
    const data = new FormData();
    for (const element of root.querySelectorAll('input[name], textarea[name], select[name]')) {
        if (element instanceof HTMLSelectElement) {
            for (const option of element.selectedOptions) data.append(element.name, option.value);
        } else if (element instanceof HTMLTextAreaElement) {
            data.append(element.name, element.value);
        } else if (element instanceof HTMLInputElement && submits(element)) {
            data.append(element.name, element.value);
        }
    }
    return formDataToObject(data);
}

function submits(input: HTMLInputElement) {
    if (input.type === 'checkbox' || input.type === 'radio') return input.checked;
    return !['file', 'submit', 'button', 'image', 'reset'].includes(input.type);
}

/** The built-in as `operation`'s page shows it: `required` there when `requiredOn` names the page or `requiredWhen` holds. */
function onPage(component: BuiltinComponent, operation: Operation, requiredWhen: boolean): BuiltinComponent {
    const required = component.required || (component.requiredOn ?? []).includes(operation) || requiredWhen;
    return required === component.required ? component : { ...component, required };
}

function shownComponents(components: AnyComponent[], operation: Operation) {
    return components.filter(
        (component) => !(Array.isArray(component.hiddenOn) && component.hiddenOn.includes(operation)),
    );
}

function UnknownComponent({ name }: { name: string }) {
    return (
        <div role="alert" className="rounded-lg border border-dashed p-3 text-sm text-muted-foreground">
            Unknown component <code className="font-mono text-foreground">{name}</code>
        </div>
    );
}

function unreachable(component: never): never {
    throw new Error(`Unhandled built-in component ${JSON.stringify(component)}`);
}

function span(columnSpan: BuiltinComponent['columnSpan']) {
    return columnSpan === 1 ? undefined : 'sm:col-span-2';
}
