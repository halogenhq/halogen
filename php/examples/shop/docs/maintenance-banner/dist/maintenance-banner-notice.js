/** @typedef {import('@halogenhq/core').HalogenHookElement<{ message: string }>} Hook */
class MaintenanceBannerNotice extends HTMLElement {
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
        text.className = 'maintenance-banner-notice';
        text.textContent = this.#props.message;
    }
}

customElements.define('maintenance-banner-notice', MaintenanceBannerNotice);
