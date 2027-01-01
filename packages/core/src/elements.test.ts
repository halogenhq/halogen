// @vitest-environment jsdom

import { router } from '@inertiajs/core';
import { expect, it, vi } from 'vitest';
import { HALOGEN_CHANGE, HALOGEN_LAYOUT, HALOGEN_VISIT, bindElement, followElementVisits } from './elements';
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

it('visits the page of the panel that an element opens, and no other address', () => {
    const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
    const failures = vi.fn((event: ErrorEvent) => event.preventDefault());
    window.addEventListener('error', failures);
    const element = document.body.appendChild(document.createElement('x-field'));
    const open = (url: string) =>
        element.dispatchEvent(new CustomEvent(HALOGEN_VISIT, { bubbles: true, detail: { url } }));
    const stop = followElementVisits();
    const panel = { path: '/admin' };
    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page: { props: { panel } } } }));

    open('/admin/orders/5?tab=items');
    expect(visit).toHaveBeenCalledExactlyOnceWith('/admin/orders/5?tab=items');
    for (const url of ['/shop', 'https://example.com/admin', 'javascript:alert(1)']) open(url);
    expect(visit).toHaveBeenCalledOnce();
    expect(failures).toHaveBeenCalledTimes(3);

    stop();
    open('/admin/orders');
    expect(visit).toHaveBeenCalledOnce();
    window.removeEventListener('error', failures);
    element.remove();
    visit.mockRestore();
});
