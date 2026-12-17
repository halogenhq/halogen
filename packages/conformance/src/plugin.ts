import {
    descriptionId,
    errorId,
    HALOGEN_CHANGE,
    HALOGEN_LAYOUT,
    layoutSlot,
    type FieldOptions,
    type FieldUpload,
    type HalogenColumnElement,
    type HalogenEntryElement,
    type HalogenFieldElement,
    type HalogenFilterElement,
    type HalogenHookElement,
    type HalogenLayoutDetail,
    type HalogenLayoutElement,
    type HalogenPageElement,
    type HalogenWidgetElement,
} from '@halogenhq/core';
import { defineHalogenElement } from '@halogenhq/core/registry';
import { fireEvent, waitFor } from '@testing-library/dom';
import { beforeAll, describe, expect, it } from 'vitest';
import type { Query } from './case.gen';
import { find, stage } from './harness';

// The panel sets them as properties.
type Props<E> = Partial<Omit<E, keyof HTMLElement>>;

type Base = {
    // What the test is called.
    name: string;
    // The `COMPONENT` of the plugin's server component, which it registers the element under.
    component: string;
    // What the element must show once connected.
    expect?: Query[];
};

// The suite hosts the field under a `<label>` of `label` for its `controlId`, with the helper text and the error that
// `describedBy` names, with `options` that find none and an `upload` that refuses every file unless `props` gives its
// own. `input` is typed into the
// control that the label names, and the element must then dispatch `halogen-change` with `detail`.
export type FieldCase = Base & {
    kind: 'field';
    label: string;
    helperText?: string;
    props: Props<HalogenFieldElement>;
    input?: { value: string; detail: unknown };
};

// The suite hosts the filter beside its label of `label`, whose id the element gets as its `labelId`. `input` is typed
// into the control that the label names, and the element must then dispatch `halogen-change` with `detail`, the
// filter's next value.
export type FilterCase = Base & {
    kind: 'filter';
    label: string;
    props: Props<HalogenFilterElement>;
    input?: { value: string; detail: unknown };
};

// The suite renders each child, a paragraph of its text, in the element's light DOM under its slot's name, which the
// element places with a `<slot>` in its shadow root.
export type LayoutCase = Base & { kind: 'layout'; props: Props<HalogenLayoutElement>; children: string[] };

// `layout` is the detail of the `halogen-layout` event that the element must dispatch once it connects.
export type PageCase = Base & { kind: 'page'; props: Props<HalogenPageElement>; layout?: HalogenLayoutDetail };

// A table cell, an entry, a widget or a render hook's component.
export type DisplayCase = Base &
    (
        | { kind: 'column'; props: Props<HalogenColumnElement> }
        | { kind: 'entry'; props: Props<HalogenEntryElement> }
        | { kind: 'widget'; props: Props<HalogenWidgetElement> }
        | { kind: 'hook'; props: Props<HalogenHookElement> }
    );

export type PluginElementCase = FieldCase | FilterCase | LayoutCase | PageCase | DisplayCase;

export type PluginElementsOptions = {
    // Imports the module that registers each element with `registerHalogenElement`, such as `() =>
    // import('../dist/redirects.js')`.
    load: () => Promise<unknown>;
    cases: PluginElementCase[];
};

type Hosted = { element: HTMLElement; changes: unknown[]; layouts: unknown[] };

const CONTROL_ID = 'plugin-field';
const LABEL_ID = 'plugin-filter-label';
const NO_OPTIONS: FieldOptions = { search: () => Promise.resolve([]), labels: () => Promise.resolve([]) };
const NO_UPLOADS: FieldUpload = () => Promise.reject(new Error('The case takes no upload.'));

// Hosts the element as the element contract says a renderer does, with its props set before it connects.
async function host(testCase: PluginElementCase, container: HTMLElement, hosted: Partial<Hosted>) {
    const tag = await defineHalogenElement(testCase.component);
    expect(tag, `the plugin's module registers ${testCase.component} and defines its custom element`).toBeDefined();
    const element = document.createElement(tag!);
    const props: Record<string, unknown> = { ...testCase.props };
    const changes: unknown[] = [];
    const layouts: unknown[] = [];
    container.addEventListener(HALOGEN_CHANGE, (event) => changes.push((event as CustomEvent).detail));
    element.addEventListener(HALOGEN_LAYOUT, (event) => layouts.push((event as CustomEvent).detail));
    if (testCase.kind === 'field') {
        const label = Object.assign(document.createElement('label'), { htmlFor: CONTROL_ID });
        label.textContent = testCase.label;
        const described = [];
        container.append(label);
        props.controlId = CONTROL_ID;
        props.options ??= NO_OPTIONS;
        props.upload ??= NO_UPLOADS;
        if (testCase.helperText) described.push(descriptionId(CONTROL_ID));
        if (testCase.props.error) described.push(errorId(CONTROL_ID));
        props.describedBy = described.join(' ') || undefined;
        Object.assign(element, props);
        container.append(element);
        if (testCase.helperText) {
            const helper = Object.assign(document.createElement('p'), { id: descriptionId(CONTROL_ID) });
            helper.textContent = testCase.helperText;
            container.append(helper);
        }
        if (testCase.props.error) {
            const error = Object.assign(document.createElement('p'), { id: errorId(CONTROL_ID) });
            error.textContent = testCase.props.error;
            container.append(error);
        }
    } else if (testCase.kind === 'filter') {
        const label = Object.assign(document.createElement('span'), { id: LABEL_ID });
        label.textContent = testCase.label;
        container.append(label);
        props.labelId = LABEL_ID;
        Object.assign(element, props);
        container.append(element);
    } else if (testCase.kind === 'layout') {
        props.slotNames = testCase.children.map((_, index) => layoutSlot(index));
        Object.assign(element, props);
        for (const [index, text] of testCase.children.entries()) {
            const child = Object.assign(document.createElement('p'), { slot: layoutSlot(index) });
            child.textContent = text;
            element.append(child);
        }
        container.append(element);
    } else {
        Object.assign(element, props);
        container.append(element);
    }
    Object.assign(hosted, { element, changes, layouts });
    return () => container.replaceChildren();
}

// Registers a Vitest test for each case over the custom elements that the plugin's module registers, so that a plugin
// checks its elements without a renderer.
export function runPluginElements({ load, cases }: PluginElementsOptions): void {
    beforeAll(load);
    const hosted: Partial<Hosted> = {};
    const scene = stage<PluginElementCase>((testCase, container) => host(testCase, container, hosted));

    describe("a plugin's custom element", { timeout: 20_000 }, () => {
        it.each(cases.map((testCase) => [testCase.name, testCase] as const))('%s', async (_, testCase) => {
            await scene.show(testCase);
            const { element, changes, layouts } = hosted as Hosted;
            if (testCase.kind !== 'layout') {
                expect(element.shadowRoot, 'the element renders into its light DOM').toBeNull();
            }
            if (testCase.kind === 'field' || testCase.kind === 'filter') {
                const [control] = await find({ label: testCase.label });
                expect(element.contains(control), 'the label names a control inside the element').toBe(true);
                if (testCase.kind === 'field') {
                    const describedBy = control.getAttribute('aria-describedby')?.split(' ') ?? [];
                    if (testCase.helperText) expect(describedBy).toContain(descriptionId(CONTROL_ID));
                    if (testCase.props.error) expect(describedBy).toContain(errorId(CONTROL_ID));
                }
                if (testCase.input) {
                    fireEvent.input(control, { target: { value: testCase.input.value } });
                    await waitFor(() =>
                        expect(changes, 'a bubbling halogen-change').toContainEqual(testCase.input!.detail),
                    );
                }
            }
            if (testCase.kind === 'layout') {
                // A closed root hides its slots from `assignedSlot` and its markup from axe.
                expect(element.shadowRoot, 'the layout attaches an open shadow root').not.toBeNull();
                const children = [...element.children].filter((child) => child.hasAttribute('slot'));
                expect(
                    children.map((child) => child.assignedSlot?.name),
                    'each child in its slot',
                ).toEqual(testCase.children.map((_, index) => layoutSlot(index)));
            }
            if (testCase.kind === 'page' && testCase.layout) {
                await waitFor(() => expect(layouts, 'the halogen-layout detail').toContainEqual(testCase.layout));
            }
            for (const query of testCase.expect ?? []) await find(query);
            await scene.audit();
        });
    });
}
