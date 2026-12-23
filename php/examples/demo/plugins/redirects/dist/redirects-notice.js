/**
 * The Redirects plugin's banner under the heading of a post's edit page, a custom element that every renderer hosts: a
 * renamed post keeps its old link, and the old links that this post kept, which still lead to it. The renderer sets its
 * render hook's props, which the panel computes for the post on each visit in the user's language, as the `props`
 * property, which renders it again, into its light DOM, where the plugin's stylesheet styles it.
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
        notice.className = 'mt-1 text-sm text-muted-foreground';
        notice.dataset.redirectsNotice = '';
        const { postPath, oldLinks, kept, oldLinksLead } = this.#props;
        const sentences = [kept.replace(':path', postPath)];
        if (oldLinks.length > 0) sentences.push(oldLinksLead.replace(':links', oldLinks.join(', ')));
        notice.textContent = sentences.join(' ');
    }
}

customElements.define('redirects-notice', RedirectsNotice);
