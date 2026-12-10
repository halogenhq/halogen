// @vitest-environment jsdom
import { defineHalogenElement, registerHalogenElement } from '@halogenhq/core/registry';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { HostComponent } from '@/components/host-component';

/** A field element that renders a text input into its light DOM, labelled by the panel's label through `controlId`. */
class Headline extends HTMLElement {
    #input = document.createElement('input');
    set controlId(id: string) {
        this.#input.id = id;
    }
    set value(value: string) {
        this.#input.value = value;
    }
    get value() {
        return this.#input.value;
    }
    connectedCallback() {
        this.append(this.#input);
        this.#input.addEventListener('input', () =>
            this.dispatchEvent(new CustomEvent('halogen-change', { detail: this.#input.value, bubbles: true })),
        );
    }
}

/** A render hook's element, which shows its props. */
class Notice extends HTMLElement {
    #props?: { text: string };
    set props(props: { text: string }) {
        this.#props = props;
        this.textContent = props.text;
    }
    get props() {
        return this.#props!;
    }
}

registerHalogenElement('Headline', 'forge-headline', async () => customElements.define('forge-headline', Headline));
registerHalogenElement('Notice', 'forge-notice', async () => customElements.define('forge-notice', Notice));
registerHalogenElement('Undefined', 'forge-undefined', () => Promise.resolve());

afterEach(cleanup);

describe('a custom element', () => {
    it("gets a field's props as properties, writes its value on halogen-change and is touched on focusout", async () => {
        const onChange = vi.fn();
        const onBlur = vi.fn();
        const props = { id: 'headline', value: 'Rust in production', onChange, onBlur, disabled: false };
        await act(async () => {
            render(
                <>
                    <label htmlFor="headline">Headline</label>
                    <HostComponent name="Headline" props={props} />
                </>,
            );
        });
        const input = screen.getByLabelText<HTMLInputElement>('Headline');
        expect(input.value).toBe('Rust in production');
        expect(input.closest('forge-headline')?.id).toBe('');

        fireEvent.input(input, { target: { value: 'Rust in practice' } });
        expect(onChange).toHaveBeenCalledWith('Rust in practice');
        fireEvent.focusOut(input);
        expect(onBlur).toHaveBeenCalled();
    });

    it("gets a render hook's props", async () => {
        await act(async () => {
            render(<HostComponent name="Notice" props={{ props: { text: 'Renamed posts keep their links.' } }} />);
        });
        expect(screen.getByText('Renamed posts keep their links.').tagName).toBe('FORGE-NOTICE');
    });

    it('renders in the first commit, with no fallback, once the platform defines it (UX-051)', async () => {
        await defineHalogenElement('Notice');
        render(
            <HostComponent
                name="Notice"
                props={{ props: { text: 'Old /posts/ links keep working.' } }}
                fallback={<p>Loading</p>}
            />,
        );
        expect(screen.queryByText('Loading')).toBeNull();
        expect(screen.getByText('Old /posts/ links keep working.').tagName).toBe('FORGE-NOTICE');
    });

    it('renders as unknown when its module defines no such tag', async () => {
        const error = vi.spyOn(console, 'error').mockImplementation(() => {});
        await act(async () => {
            render(<HostComponent name="Undefined" props={{}} />);
        });
        expect(screen.getByRole('alert').textContent).toContain('Undefined');
        error.mockRestore();
    });
});
