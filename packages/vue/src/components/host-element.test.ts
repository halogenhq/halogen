// @vitest-environment jsdom
import { defineHalogenElement, registerHalogenElement } from '@halogenhq/core/registry';
import { screen } from '@testing-library/vue';
import { afterEach, describe, expect, it } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import HostComponent from '@/components/host-component.vue';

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

afterEach(cleanup);

describe('a custom element', () => {
    it('renders in the first commit, with no fallback, once the platform defines it (UX-051)', async () => {
        await defineHalogenElement('Notice');
        await render(() =>
            h(HostComponent, {
                name: 'Notice',
                props: { props: { text: 'Old /posts/ links keep working.' } },
                fallback: h('p', null, 'Loading'),
            }),
        );
        expect(screen.queryByText('Loading')).toBeNull();
        expect(screen.getByText('Old /posts/ links keep working.').tagName).toBe('FORGE-NOTICE');
    });
});
