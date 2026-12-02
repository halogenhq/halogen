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
import * as grid from '@/components/fields/grid';
import * as section from '@/components/fields/section';
import * as select from '@/components/fields/select';
import * as textInput from '@/components/fields/text-input';
import * as textarea from '@/components/fields/textarea';
import * as toggle from '@/components/fields/toggle';
import { resolveFields, type FieldState } from '@/lib/expr';
import {
    isBuiltin,
    isLayout,
    type AnyComponent,
    type ColumnSpan,
    type FieldComponent,
    type FieldProps,
    type LayoutComponent,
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

/** What every component of the form renders with, inside layouts or not. */
type Context = Omit<Props, 'components'> & { optionLabels: Record<string, string>; states: Map<string, FieldState> };

const settled: FieldState = { hidden: false, required: false, disabled: false };

/** The error of a field whose conditions never settle, which the form then leaves out, as the server rejects it. */
const UNSETTLED = "This field's conditions never settle.";

/**
 * Renders the form's components and evaluates their `visibleWhen`, `hiddenWhen`, `requiredWhen` and `disabledWhen`
 * as the user edits it, without a request. A conditionally hidden field stays mounted, so that it keeps its input,
 * inside a disabled `fieldset`, so that, like a disabled field, it submits nothing. Layouts nest components in their
 * `children`, whose fields the form submits as its own.
 */
export function FormRenderer({ components, operation, record, errors, resourceUrl, optionLabels = {} }: Props) {
    const root = useRef<HTMLDivElement>(null);
    const [data, setData] = useState(() => initialData(components, operation, record));
    const { states, unsettled } = useMemo(() => resolve(components, operation, data), [components, operation, data]);
    const timer = useRef<ReturnType<typeof setTimeout>>(undefined);

    const read = () => {
        if (!root.current) return;
        const next = readInputs(root.current);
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

    const context: Context = {
        operation,
        record,
        errors: { ...Object.fromEntries(unsettled.map((name) => [name, UNSETTLED])), ...errors },
        resourceUrl,
        optionLabels,
        states,
    };

    return (
        <grid.GridLayout
            ref={root}
            columns={2}
            onChange={refresh}
            onClick={refresh}
            onKeyUp={refresh}
            onPointerUp={refresh}
        >
            <Items components={components} columns={2} fallback="full" context={context} />
        </grid.GridLayout>
    );
}

/** The components of a grid of `columns` columns. Each spans its `columnSpan`, or else `fallback`. */
function Items({
    components,
    columns,
    fallback,
    context,
}: {
    components: AnyComponent[];
    columns: number;
    fallback: ColumnSpan;
    context: Context;
}) {
    const { operation, record, errors, resourceUrl, optionLabels, states } = context;
    return shownComponents(components, operation).map((component, index) => {
        if (!isBuiltin(component)) {
            return (
                <div key={index} className="sm:col-span-full">
                    <UnknownComponent name={component.component} />
                </div>
            );
        }
        const span = grid.columnSpan(component.columnSpan ?? fallback, columns);
        if (isLayout(component)) {
            return (
                <div key={`layout-${index}`} className={cn('min-w-0', span.className)} style={span.style}>
                    <Layout component={component} context={context} />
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
                    span.className,
                )}
                style={span.style}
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
    });
}

/** A section's components are laid out like the form's, and a grid's take one of its columns each by default. */
function Layout({ component, context }: { component: LayoutComponent; context: Context }) {
    switch (component.component) {
        case 'Section':
            return (
                <section.SectionLayout
                    component={component}
                    invalid={shownFields(component.children, context.operation).some(
                        ({ name }) => context.errors[name],
                    )}
                >
                    <grid.GridLayout columns={2}>
                        <Items components={component.children} columns={2} fallback="full" context={context} />
                    </grid.GridLayout>
                </section.SectionLayout>
            );
        case 'Grid':
            return (
                <grid.GridLayout columns={component.columns}>
                    <Items components={component.children} columns={component.columns} fallback={1} context={context} />
                </grid.GridLayout>
            );
        default:
            return unreachable(component);
    }
}

function BuiltinField({
    component,
    value,
    error,
    resourceUrl,
    optionLabel,
}: FieldProps<FieldComponent> & { resourceUrl: string; optionLabel?: string }) {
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
    const fields = shownFields(components, operation);
    return resolveFields(fields, (excluded) => {
        const values = { ...data };
        for (const component of fields) {
            if (excluded.has(component.name)) delete values[component.name];
            else values[component.name] = transform(component, data[component.name]);
        }
        return values;
    });
}

function transform(component: FieldComponent, value: FormDataConvertible) {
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
        shownFields(components, operation).map((component) => [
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
function onPage(component: FieldComponent, operation: Operation, requiredWhen: boolean): FieldComponent {
    const required = component.required || (component.requiredOn ?? []).includes(operation) || requiredWhen;
    return required === component.required ? component : { ...component, required };
}

function shownComponents(components: AnyComponent[], operation: Operation) {
    return components.filter(
        (component) =>
            !('hiddenOn' in component && Array.isArray(component.hiddenOn) && component.hiddenOn.includes(operation)),
    );
}

/** The built-in fields that `operation`'s page shows, inside layouts or not. */
function shownFields(components: AnyComponent[], operation: Operation): FieldComponent[] {
    return shownComponents(components, operation).flatMap((component) => {
        if (!isBuiltin(component)) return [];
        return isLayout(component) ? shownFields(component.children, operation) : [component];
    });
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
