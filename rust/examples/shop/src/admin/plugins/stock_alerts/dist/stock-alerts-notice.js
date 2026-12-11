/**
 * The Stock alerts plugin's notice at the end of the sidebar's navigation, a custom element that every renderer hosts:
 * how many active products run low on stock, with a link that downloads their list. It shows nothing when none does.
 * The renderer sets the render hook's props, which the panel computes on each visit, as the `props` property, which
 * renders it again, into its light DOM, where the plugin's stylesheet styles it.
 *
 * @typedef {import('@halogenhq/core').HalogenHookElement<import('../../../../../resources/js/halogen/stock-alerts-notice.schema').StockAlertsNoticeProps>} Notice
 */
class StockAlertsNotice extends HTMLElement {
    /** @type {Notice['props'] | undefined} */
    #props;

    /** @param {Notice['props']} props */
    set props(props) {
        this.#props = props;
        this.#render();
    }

    get props() {
        return this.#props;
    }

    connectedCallback() {
        this.#render();
    }

    #render() {
        if (!this.isConnected || !this.#props) return;
        this.replaceChildren();
        const { count, threshold, url } = this.#props;
        if (count === 0) return;
        const notice = this.appendChild(document.createElement('p'));
        notice.className = 'stock-alerts-notice';
        notice.append(`${count === 1 ? '1 product has' : `${count} products have`} fewer than ${threshold} units. `);
        const link = notice.appendChild(document.createElement('a'));
        link.href = url;
        link.download = 'low-stock.csv';
        link.textContent = 'Download the list';
    }
}

customElements.define('stock-alerts-notice', StockAlertsNotice);
