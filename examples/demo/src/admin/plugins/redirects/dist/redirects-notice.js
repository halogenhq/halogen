/**
 * The Redirects plugin's notice at the end of the sidebar's navigation, a custom element that every renderer hosts: a
 * renamed post keeps its old link. It hides while the sidebar shows only icons. The renderer sets its render hook's
 * props as the `props` property, which renders it again, into its light DOM, where the panel's theme styles it.
 *
 * @typedef {import('../../../../../resources/js/halogen/redirects-notice.gen').RedirectsNoticeProps} RedirectsNoticeProps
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
        notice.className = 'px-4 py-2 text-small text-muted-foreground group-data-[collapsible=icon]:hidden';
        notice.dataset.redirectsNotice = '';
        notice.textContent = `Renamed posts keep their old ${this.#props.postPath} links.`;
    }
}

customElements.define('redirects-notice', RedirectsNotice);
