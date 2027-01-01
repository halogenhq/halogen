import { html } from 'lit';
import { unsafeHTML } from 'lit/directives/unsafe-html.js';

// `drawing` is one that `lucide-static` exports.
export function icon(drawing) {
    return html`<span class="flex size-4 shrink-0 *:size-full" aria-hidden="true">${unsafeHTML(drawing)}</span>`;
}
