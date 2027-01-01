import { html, nothing } from 'lit';
import { formatMoment } from './words.js';

// The paper is white in both modes, since the picture is dark ink on white wherever it goes.
export const PAPER = 'signature-paper block aspect-2/1 w-full max-w-120 rounded-lg border border-input';

// A saved signature: its picture, what the signer agreed to and when.
export function signed({ signature, props, t }) {
    const key = signature.method === 'typed' ? 'signedTyped' : 'signed';
    return html`
        ${
            signature.url
                ? html`<img
                      class="${PAPER} object-contain"
                      alt=${t('picture', { name: signature.signer })}
                      loading="lazy"
                      src=${signature.url}
                  />`
                : nothing
        }
        ${signature.statement ? html`<p>${signature.statement}</p>` : nothing}
        <p class="text-muted-foreground">
            <time datetime=${signature.signedAt}>${t(key, { date: formatMoment(signature.signedAt, props) })}</time>
        </p>
    `;
}
