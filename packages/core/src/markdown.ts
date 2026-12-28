/** @module @internal */

// `@halogenhq/core/markdown`: Markdown as the panel draws it, sanitized, which only the parts that show it load.
import DOMPurify from 'dompurify';
import { Marked, type Tokens } from 'marked';
import { isPanelUrl } from './url';

const fields = new Marked({ async: false, gfm: true });

// A field's value, written by anyone who could save the record: Markdown as GitHub writes it, or a rich editor's HTML.
export function renderMarkdown(source: string, { markdown = true }: { markdown?: boolean } = {}): string {
    return DOMPurify.sanitize(markdown ? fields.parse(source, { async: false }) : source);
}

// What an answer of the assistant may draw. The model writes it, and a record that it read may have told it what to
// write, so it holds no image and no HTML, and links only within the panel: nothing in it makes a request to another
// site, nor carries data there on a click.
const ANSWER = {
    ALLOWED_TAGS:
        'p br hr strong em del code pre blockquote ul ol li a h1 h2 h3 h4 h5 h6 table thead tbody tr th td'.split(' '),
    ALLOWED_ATTR: ['href', 'start', 'align'],
};

const answers = new Map<string, Marked>();

// An answer of the assistant in the panel at `panelPath`: an image shows its text, HTML shows as written, and a link
// that leaves the panel shows its text alone. A narrow no-break space keeps its words together at a space's width.
export function renderAnswer(markdown: string, panelPath: string): string {
    let marked = answers.get(panelPath);
    if (!marked) {
        marked = new Marked({
            async: false,
            gfm: true,
            renderer: {
                html: ({ text }) => escape(text),
                image: ({ text }) => escape(text),
                link(token: Tokens.Link) {
                    const text = this.parser.parseInline(token.tokens);
                    return isPanelUrl(token.href, panelPath) ? `<a href="${escape(token.href)}">${text}</a>` : text;
                },
            },
        });
        answers.set(panelPath, marked);
    }
    // Models copy ICU's U+202F into times, which Inter lacks, so engines borrow a glyph that runs the words together.
    return DOMPurify.sanitize(marked.parse(markdown.replaceAll('\u202f', '\u00a0'), { async: false }), ANSWER);
}

// What a screen reader hears of an answer: its words without the Markdown's marks, a block apart from the next.
export function answerText(markdown: string, panelPath: string): string {
    const body = new DOMParser().parseFromString(renderAnswer(markdown, panelPath), 'text/html').body;
    for (const block of body.querySelectorAll('p, li, h1, h2, h3, h4, h5, h6, pre, blockquote, th, td'))
        block.append(' ');
    return (body.textContent ?? '').replace(/\s+/g, ' ').trim();
}

function escape(text: string): string {
    return text.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;').replaceAll('"', '&quot;');
}
