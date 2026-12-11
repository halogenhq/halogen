/**
 * The Redirects plugin's banner under the heading of a post's edit page, a custom element that every renderer hosts: a
 * renamed post keeps its old link, and the old links that this post kept, which still lead to it. The renderer sets its
 * render hook's props, which the panel computes for the post on each visit, as the `props` property, which renders it
 * again, into its light DOM, where the plugin's stylesheet styles it.
 *
 * @typedef {import('../resources/js/halogen/redirects-notice.schema').RedirectsNoticeProps} RedirectsNoticeProps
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
        const { postPath, oldLinks } = this.#props;
        notice.textContent =
            oldLinks.length === 0
                ? `Renamed posts keep their old ${postPath} links.`
                : `Renamed posts keep their old ${postPath} links. This post's old links lead here: ${oldLinks.join(', ')}.`;
    }
}

customElements.define('redirects-notice', RedirectsNotice);
