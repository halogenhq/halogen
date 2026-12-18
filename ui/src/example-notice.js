/**
 * The `ExampleNotice` render hook's component, a custom element that every renderer hosts where the hook renders. The panel
 * sets its `HookComponent`'s props as the `props` property, again on each render, and the element renders into its light
 * DOM, where the panel's theme styles it.
 *
 * @typedef {import('@halogenhq/core').HalogenHookElement<import('../resources/js/halogen/example-notice.schema').ExampleNoticeProps>} Hook
 */
class ExampleNotice extends HTMLElement {
    /** @type {Hook['props'] | undefined} */
    #props;

    /** @param {Hook['props']} props */
    set props(props) {
        this.#props = props;
        this.#render();
    }

    connectedCallback() {
        this.#render();
    }

    #render() {
        if (!this.isConnected || !this.#props) return;
        const text = this.querySelector('p') ?? this.appendChild(document.createElement('p'));
        text.className = 'px-4 py-2 text-xs text-muted-foreground';
        text.textContent = 'Example';
    }
}

customElements.define('example-notice', ExampleNotice);
