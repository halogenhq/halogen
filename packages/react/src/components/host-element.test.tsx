// @vitest-environment jsdom
import { defineHalogenElement, registerHalogenElement } from '@halogenhq/core/registry';
import { act, cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { HostComponent } from '@/components/host-component';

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

registerHalogenElement('Notice', 'forge-notice', async () => customElements.define('forge-notice', Notice));
registerHalogenElement('Undefined', 'forge-undefined', () => Promise.resolve());

afterEach(cleanup);

describe('a custom element', () => {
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
        const error = vi.spyOn(window, 'reportError').mockImplementation(() => {});
        await act(async () => {
            render(<HostComponent name="Undefined" props={{}} />);
        });
        expect(screen.getByRole('alert').textContent).toContain('Undefined');
        error.mockRestore();
    });
});
