/**
 * The Redirects plugin's notice for editors at the end of the sidebar's navigation, a custom element that every
 * renderer hosts: how many redirects lead to a post that no longer exists, with a link that downloads their list. It
 * shows nothing when none does, and hides while the sidebar shows only icons. The renderer sets its render hook's
 * props, which the panel computes on each visit, as the `props` property, which renders it again, into its light DOM,
 * where the plugin's stylesheet styles it.
 *
 * @typedef {import('../../../../../resources/js/halogen/broken-links-notice.schema').BrokenLinksNoticeProps} BrokenLinksNoticeProps
 */
class BrokenLinksNotice extends HTMLElement {
    /** @type {BrokenLinksNoticeProps | undefined} */
    #props;

    /** @param {BrokenLinksNoticeProps} props */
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
        const { count, url } = this.#props;
        if (count === 0) return;
        const notice = this.appendChild(document.createElement('p'));
        notice.className = 'px-4 py-2 text-sm text-muted-foreground in-data-[collapsible=icon]:hidden';
        notice.append(`${count === 1 ? '1 redirect leads' : `${count} redirects lead`} nowhere. `);
        const link = notice.appendChild(document.createElement('a'));
        link.href = url;
        link.className = 'text-primary-text underline underline-offset-4';
        link.download = 'broken-links.csv';
        link.textContent = 'Download the list';
    }
}

customElements.define('broken-links-notice', BrokenLinksNotice);
