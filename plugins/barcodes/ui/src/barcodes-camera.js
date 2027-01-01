import { html, LitElement, nothing } from 'lit';
import { BUTTON, OUTLINE } from './parts.js';
import { translator } from './words.js';

const PROBLEMS = {
    NotAllowedError: 'refused',
    SecurityError: 'refused',
    NotFoundError: 'missing',
    OverconstrainedError: 'missing',
    NotReadableError: 'busy',
    AbortError: 'busy',
};

// Between two frames, so that a phone stays cool.
const PAUSE = 100;

/**
 * The camera of `BarcodesInput` and `BarcodesScan`, which runs while the element is on the page. It sends
 * `barcodes-read` with the first code that it reads, and `barcodes-stop` when the user stops it or leaves the tab. Each
 * takes the element off the page.
 * @typedef {import('../resources/js/halogen/barcodes-scan.schema').CameraLabels} Labels
 */
class BarcodesCamera extends LitElement {
    static properties = {
        labels: { attribute: false },
        formats: { attribute: false },
        _problem: { state: true },
        _hasLight: { state: true },
        _isLit: { state: true },
    };

    /** @type {MediaStream | undefined} */
    #stream;
    // Counts the starts and the stops, so that what an older start waited for is dropped.
    #run = 0;
    #leaving = () => document.hidden && this.#send('barcodes-stop');

    constructor() {
        super();
        /** @type {Labels | undefined} */
        this.labels = undefined;
        /** @type {string[]} */
        this.formats = [];
        /** @type {'refused' | 'missing' | 'busy' | 'failed' | undefined} */
        this._problem = undefined;
        this._hasLight = false;
        this._isLit = false;
    }

    // The panel's stylesheet and its tokens reach the light DOM alone.
    createRenderRoot() {
        return this;
    }

    connectedCallback() {
        super.connectedCallback();
        document.addEventListener('visibilitychange', this.#leaving);
        void this.#start();
    }

    disconnectedCallback() {
        super.disconnectedCallback();
        document.removeEventListener('visibilitychange', this.#leaving);
        this.#stop();
    }

    render() {
        if (!this.labels) return nothing;
        const t = translator(this.labels);
        return html`
            <div class="flex flex-col gap-2">
                <video
                    class="max-h-[50dvh] w-full rounded-lg bg-muted"
                    aria-hidden="true"
                    playsinline
                    .muted=${true}
                    ?hidden=${this._problem !== undefined}
                ></video>
                <p role="status" class="text-sm ${this._problem ? 'text-destructive' : 'text-muted-foreground'}">
                    ${t(this._problem ?? 'hint')}
                </p>
                <div class="flex flex-wrap gap-2">
                    ${
                        this._hasLight && !this._problem
                            ? html`<button
                                  type="button"
                                  class="${BUTTON} ${OUTLINE}"
                                  aria-pressed=${this._isLit ? 'true' : 'false'}
                                  @click=${this.#light}
                              >
                                  ${t('light')}
                              </button>`
                            : nothing
                    }
                    <button
                        type="button"
                        class="${BUTTON} ${OUTLINE}"
                        data-stop
                        @click=${() => this.#send('barcodes-stop')}
                    >
                        ${t('stop')}
                    </button>
                </div>
            </div>
        `;
    }

    async #start() {
        const run = ++this.#run;
        try {
            // The reader loads while the browser asks for the camera.
            const reader = import('./reader.js');
            reader.catch(() => {});
            const stream = await navigator.mediaDevices.getUserMedia({
                audio: false,
                video: { facingMode: 'environment', width: { ideal: 1280 } },
            });
            // The element left while the browser asked.
            if (run !== this.#run) {
                stop(stream);
                return;
            }
            this.#stream = stream;
            const { readerOf } = await reader;
            await this.#watch(stream, readerOf(this.formats), run);
        } catch (error) {
            if (run === this.#run) this.#fail(PROBLEMS[error?.name] ?? 'failed');
        }
    }

    async #watch(stream, read, run) {
        await this.updateComplete;
        if (run !== this.#run) return;
        const [track] = stream.getVideoTracks();
        // Another application took it.
        track.addEventListener('ended', () => run === this.#run && this.#fail('busy'));
        this._hasLight = track.getCapabilities?.().torch === true;
        const video = /** @type {HTMLVideoElement} */ (this.querySelector('video'));
        video.srcObject = stream;
        await video.play();
        while (run === this.#run) {
            const code = video.videoWidth > 0 ? await read(video) : undefined;
            if (run !== this.#run) return;
            if (code) {
                this.#send('barcodes-read', code);
                return;
            }
            await new Promise((resume) => setTimeout(resume, PAUSE));
        }
    }

    #light() {
        const isLit = !this._isLit;
        this.#stream
            ?.getVideoTracks()[0]
            .applyConstraints({ advanced: [/** @type {MediaTrackConstraintSet} */ ({ torch: isLit })] })
            .then(
                () => {
                    this._isLit = isLit;
                },
                () => {
                    this._hasLight = false;
                },
            );
    }

    #send(event, detail) {
        this.#stop();
        this.dispatchEvent(new CustomEvent(event, { detail }));
    }

    #fail(problem) {
        this.#stop();
        this._problem = problem;
    }

    #stop() {
        this.#run += 1;
        stop(this.#stream);
        this.#stream = undefined;
    }
}

/** @param {MediaStream | undefined} stream */
function stop(stream) {
    for (const track of stream?.getTracks() ?? []) track.stop();
}

customElements.define('barcodes-camera', BarcodesCamera);
