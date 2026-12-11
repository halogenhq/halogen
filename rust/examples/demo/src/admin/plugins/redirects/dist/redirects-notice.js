/**
 * The Redirects plugin's banner under the heading of a post's edit page, a custom element that every renderer hosts: a
 * renamed post keeps its old link. The renderer sets its render hook's props as the `props` property, which renders it
 * again, into its light DOM, where the plugin's stylesheet styles it.
 *
 * @typedef {import('../../../../../resources/js/halogen/redirects-notice.schema').RedirectsNoticeProps} RedirectsNoticeProps
 */
class RedirectsNotice extends HTMLElement {
    /** @type {RedirectsNoticeProps | undefined} */
    #props;

    /** @param {RedirectsNoticeProps} props */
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
        const notice = this.querySelector('p') ?? this.appendChild(document.createElement('p'));
        notice.className = 'mt-2 rounded-lg border border-border bg-inset px-3 py-2 text-sm text-muted-foreground';
        notice.dataset.redirectsNotice = '';
        notice.textContent = `Renamed posts keep their old ${this.#props.postPath} links.`;
    }
}

customElements.define('redirects-notice', RedirectsNotice);
