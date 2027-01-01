// The `EmailTextsPreview` entry: the sample email with the words of the open form in it, drawn as the user types. The
// frame is a sandbox without scripts, so what a user writes can't act as another.
import { documentOf, filledHtml, filledText } from './filled.js';

const DELAY = 300;

/**
 * @typedef {import('../resources/js/halogen/email-texts-preview.schema').EmailTextsPreviewProps} Props
 * @typedef {import('../resources/js/halogen/email-texts-preview.schema').EmailTextsPreviewValue} Value
 */
class EmailTextsPreview extends HTMLElement {
    /** @type {Props | undefined} */
    #props;
    /** @type {Value | null} */
    #value = null;
    #component;
    #form;
    #stop;
    #timer;
    #width = 'desktop';
    #subject;
    #frame;
    #drawn;

    set props(props) {
        if (JSON.stringify(props) === JSON.stringify(this.#props)) return;
        this.#props = props;
        this.#draw();
    }

    set value(value) {
        if (JSON.stringify(value) === JSON.stringify(this.#value)) return;
        this.#value = value;
        this.#draw();
    }

    set component(component) {
        const label = this.#component?.label;
        this.#component = component;
        if (component?.label !== label) this.#draw();
    }

    set form(form) {
        if (form === this.#form) return;
        this.#form = form;
        this.#draw();
    }

    connectedCallback() {
        this.#draw();
    }

    disconnectedCallback() {
        this.#clear();
    }

    #clear() {
        this.#stop?.();
        clearTimeout(this.#timer);
        this.#stop = this.#timer = this.#subject = this.#frame = this.#drawn = undefined;
    }

    #draw() {
        if (!this.isConnected || !this.#props) return;
        this.#clear();
        const { labels } = this.#props;
        if (!this.#value?.frame) {
            const failed = document.createElement('p');
            failed.className = 'text-sm text-muted-foreground';
            failed.textContent = labels.failed;
            this.replaceChildren(failed);
            return;
        }
        const line = document.createElement('p');
        line.className = 'halogen-email-subject';
        const name = document.createElement('span');
        name.className = 'text-muted-foreground';
        name.textContent = `${labels.subject}: `;
        this.#subject = document.createElement('span');
        line.append(name, this.#subject);

        const bar = document.createElement('div');
        bar.className = 'halogen-email-bar';
        bar.append(line, this.#widths());

        this.#frame = document.createElement('iframe');
        this.#frame.title = this.#component?.label ?? '';
        this.#frame.setAttribute('sandbox', '');
        this.#frame.dataset.width = this.#width;
        const stage = document.createElement('div');
        stage.className = 'halogen-email-stage';
        stage.append(this.#frame);

        this.replaceChildren(bar, stage);
        this.#fill();
        this.#stop = this.#form?.subscribe(() => {
            clearTimeout(this.#timer);
            this.#timer = setTimeout(() => this.#fill(), DELAY);
        });
    }

    #widths() {
        const { labels } = this.#props;
        const group = document.createElement('div');
        group.className = 'halogen-email-widths';
        group.setAttribute('role', 'group');
        group.setAttribute('aria-label', labels.width);
        const buttons = ['desktop', 'phone'].map((width) => {
            const button = document.createElement('button');
            button.type = 'button';
            button.textContent = labels[width];
            button.setAttribute('aria-pressed', String(width === this.#width));
            button.addEventListener('click', () => {
                this.#width = this.#frame.dataset.width = width;
                for (const other of buttons) other.setAttribute('aria-pressed', String(other === button));
            });
            return button;
        });
        group.append(...buttons);
        return group;
    }

    // The open form's words, or the saved ones on a page without a form.
    #words(name) {
        const typed = this.#form?.get(name);
        return typeof typed === 'string' ? typed : this.#value[name];
    }

    #fill() {
        const { values, frame } = this.#value;
        const subject = filledText(this.#words('subject'), values);
        this.#subject.textContent = subject;
        const drawn = documentOf(frame, {
            subject,
            body: filledHtml(this.#words('body'), values),
            subjectSlot: this.#props.subjectSlot,
            bodySlot: this.#props.bodySlot,
            nonce: document.querySelector('meta[property="csp-nonce"]')?.nonce,
        });
        // A frame that loads again scrolls back to its top.
        if (drawn !== this.#drawn) this.#frame.srcdoc = this.#drawn = drawn;
    }
}

customElements.define('email-texts-preview', EmailTextsPreview);
