import {
    descriptionId,
    errorId,
    HALOGEN_CHANGE,
    HALOGEN_LAYOUT,
    layoutSlot,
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

/** The props that the panel sets on an element of a kind, as properties, but those of every element. */
type Props<E> = Partial<Omit<E, keyof HTMLElement>>;

type Base = {
    /** What the test is called. */
    name: string;
    /** The name that the plugin registers the element under, its server component's `COMPONENT`. */
    component: string;
    /** What the element must show once connected, as `runCorpus`'s cases query it. */
    expect?: Query[];
};

/**
 * A field's control. The suite hosts it as the panel does: under a `<label>` of `label` for its `controlId`, with the
 * helper text and the error that `describedBy` names. `input`, when it is given, is typed into the control that the
 * label names, and the element must then dispatch `halogen-change` with `detail` as its detail.
 */
export type FieldCase = Base & {
    kind: 'field';
    label: string;
    helperText?: string;
    props: Props<HalogenFieldElement>;
    input?: { value: string; detail: unknown };
};

/**
 * A filter's control. The suite hosts it as the panel does: beside the filter's label of `label`, whose id the element
 * gets as its `labelId`. `input`, when it is given, is typed into the control that the label names, and the element
 * must then dispatch `halogen-change` with `detail` as its detail, the filter's next value.
 */
export type FilterCase = Base & {
    kind: 'filter';
    label: string;
    props: Props<HalogenFilterElement>;
    input?: { value: string; detail: unknown };
};

/**
 * A layout. The suite hosts it as the panel does: with a slot's name for each of `children`, as its `slotNames`, and
 * each child, a paragraph of its text, in the element's light DOM under that slot, which the element places with a
 * `<slot>` of that name in its shadow root.
 */
export type LayoutCase = Base & { kind: 'layout'; props: Props<HalogenLayoutElement>; children: string[] };

/**
 * A custom page. `layout`, when it is given, is the detail of the `halogen-layout` event that the element must
 * dispatch once it connects.
 */
export type PageCase = Base & { kind: 'page'; props: Props<HalogenPageElement>; layout?: HalogenLayoutDetail };

/** A table cell, an entry, a widget or a render hook's component, which shows the props it is given. */
export type DisplayCase = Base &
    (
        | { kind: 'column'; props: Props<HalogenColumnElement> }
        | { kind: 'entry'; props: Props<HalogenEntryElement> }
        | { kind: 'widget'; props: Props<HalogenWidgetElement> }
        | { kind: 'hook'; props: Props<HalogenHookElement> }
    );

/** A case of a plugin's custom element: its kind, the props it gets and what it must then show and do. */
export type PluginElementCase = FieldCase | FilterCase | LayoutCase | PageCase | DisplayCase;

export type PluginElementsOptions = {
    /**
     * Imports the plugin's custom-element module, which registers each element with `registerHalogenElement`, as the
     * panel's page does, such as `() => import('../dist/redirects.js')`.
     */
    load: () => Promise<unknown>;
    cases: PluginElementCase[];
};

/** What a hosted case left for its test to check: its element, and the events it dispatched. */
type Hosted = { element: HTMLElement; changes: unknown[]; layouts: unknown[] };

const CONTROL_ID = 'plugin-field';
const LABEL_ID = 'plugin-filter-label';

/**
 * Hosts `testCase`'s element in `container` as the element contract says a renderer does: its props set as properties
 * before it connects, a field's `controlId` and `describedBy` among them, under the field's label and beside its helper
 * text and error, a filter's `labelId` beside its label, and a layout's `slotNames` over its children, in its light DOM.
 */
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

/**
 * Registers a Vitest test for each of a plugin's `cases`, over the custom elements that its module registers, hosted
 * the way the element contract (`@halogenhq/core`'s `elements.ts`) says every renderer hosts them, so that a plugin
 * checks its elements without a renderer. Each test fails when the module doesn't define the registered tag, when the
 * element but a layout renders into a shadow root rather than its light DOM, when a field's or a filter's label doesn't
 * name a control inside the element, when a field's control doesn't carry `describedBy` as its `aria-describedby`, when
 * typing into a field's or a filter's control dispatches no bubbling `halogen-change` with the expected detail, when a
 * layout attaches no open shadow root or leaves a child out of the slot that its `slotNames` names, when a page
 * dispatches another `halogen-layout` detail, when the element doesn't show what the case expects, when anything logs an
 * error, and when axe finds a WCAG 2.2 A or AA violation.
 */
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
