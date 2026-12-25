// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createFormSession, type FormSessionOptions } from './form-session';
import { hostForm, takesForm } from './host-form';
import type { Component, Operation } from './contract.gen';

const components = [
    { component: 'TextInput', name: 'title', label: 'Title' },
    { component: 'TextInput', name: 'locked', label: 'Locked', disabled: true },
    { component: 'TextInput', name: 'fixed', label: 'Fixed', readOnly: true },
    {
        component: 'TextInput',
        name: 'embargo',
        label: 'Embargo',
        hiddenWhen: { op: 'eq', field: 'title', value: 'Open' },
    },
] as unknown as Component[];

const stops: (() => void)[] = [];
afterEach(() => stops.splice(0).forEach((stop) => stop()));

function open(operation: Operation = 'edit') {
    const record = { title: 'Open', locked: 'a', fixed: 'b', embargo: 'c' };
    const options = { components, operation, record, t: (key: string) => key, notify: vi.fn() };
    const session = createFormSession(options as unknown as FormSessionOptions);
    stops.push(session.subscribe(() => {}));
    return session;
}

describe('hostForm', () => {
    it('is the same object for the same form', () => {
        const session = open();
        expect(hostForm(session)).toBe(hostForm(session));
        expect(hostForm(open())).not.toBe(hostForm(session));
    });

    it('writes a value as the user would', () => {
        const session = open();
        const form = hostForm(session);
        const told = vi.fn();
        const stop = form.subscribe(told);
        form.set('title', 'Closed');
        expect(form.get('title')).toBe('Closed');
        expect(form.getSnapshot().values.title).toBe('Closed');
        expect(session.getSnapshot().isDirty).toBe(true);
        expect(told).toHaveBeenCalled();
        stop();
        told.mockClear();
        form.set('title', 'Open');
        expect(told).not.toHaveBeenCalled();
    });

    it("leaves a field that the user can't change, or that the form lacks", () => {
        const form = hostForm(open());
        for (const name of ['locked', 'fixed', 'embargo', 'missing']) form.set(name, 'x');
        const read = () => ['locked', 'fixed', 'embargo', 'missing'].map((name) => form.get(name));
        expect(read()).toEqual(['a', 'b', 'c', undefined]);
        form.set('title', 'Closed');
        form.set('embargo', 'x');
        expect(form.get('embargo'), 'once it shows').toBe('x');
        const viewed = hostForm(open('view'));
        viewed.set('title', 'x');
        expect([viewed.operation, viewed.get('title')]).toEqual(['view', 'Open']);
    });
});

describe('takesForm', () => {
    it("leaves out an element whose own `form` can't be set", () => {
        class Associated extends HTMLElement {
            static formAssociated = true;
            get form() {
                return null;
            }
        }
        class Settable extends Associated {
            override get form() {
                return null;
            }
            override set form(_: null) {}
        }
        customElements.define('x-associated', Associated);
        customElements.define('x-inherits', class extends Associated {});
        customElements.define('x-settable', Settable);
        customElements.define('x-plain', class extends HTMLElement {});
        expect(['x-associated', 'x-inherits', 'x-settable', 'x-plain'].map(takesForm)).toEqual([
            false,
            false,
            true,
            true,
        ]);
    });
});
