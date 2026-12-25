// @vitest-environment jsdom

import { expect, it, vi } from 'vitest';
import { HALOGEN_CHANGE, HALOGEN_LAYOUT, bindElement } from './elements';
import type { HostForm } from './host-form';

customElements.define('x-field', class extends HTMLElement {});
customElements.define(
    'x-own-form',
    class extends HTMLElement {
        get form() {
            return null;
        }
    },
);

const form = {} as HostForm;

it("sets a page's title under a name that no element has", () => {
    const { properties, listeners } = bindElement('x-field', { controlId: 'title', title: 'Posts', value: null });
    expect(properties).toEqual({ controlId: 'title', pageTitle: 'Posts', value: null });
    expect(listeners).toEqual({});
});

it('sets no property for a prop that is missing', () => {
    expect(bindElement('x-field', { value: 1 }).properties).toEqual({ value: 1 });
});

it('gives the form to an element that takes one', () => {
    expect(bindElement('x-field', {}, { form }).properties).toEqual({ form });
    expect(bindElement('x-own-form', {}, { form }).properties).toEqual({});
});

it("calls the props' callbacks with what the events carry", () => {
    const [onChange, onBlur, onLayout] = [vi.fn(), vi.fn(), vi.fn()];
    const { properties, listeners } = bindElement('x-field', { onChange, onBlur }, { onLayout });
    const element = document.createElement('x-field');
    for (const [event, listener] of Object.entries(listeners)) element.addEventListener(event, listener);
    element.dispatchEvent(new CustomEvent(HALOGEN_CHANGE, { detail: 7 }));
    element.dispatchEvent(new FocusEvent('focusout'));
    element.dispatchEvent(new CustomEvent(HALOGEN_LAYOUT, { detail: { title: 'Posts' } }));
    expect(onChange).toHaveBeenCalledExactlyOnceWith(7);
    expect(onBlur).toHaveBeenCalledExactlyOnceWith();
    expect(onLayout).toHaveBeenCalledExactlyOnceWith({ title: 'Posts' });
    expect(properties).toEqual({});
});
