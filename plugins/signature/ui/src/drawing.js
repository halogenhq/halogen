import SignaturePad from 'signature_pad';

const INK = 'rgb(17, 24, 39)';
const PAPER = 'rgb(255, 255, 255)';

// One face for the whole name: a script face lacks the letters of many languages, and the browser would mix in another.
const typeface = (size) => `italic ${size}px Georgia, 'Times New Roman', serif`;

// Sharp enough to print, and small enough to upload, on any screen.
const pixelRatio = () => Math.min(Math.max(window.devicePixelRatio || 1, 2), 3);

function scaled(strokes, by) {
    return strokes.map((stroke) => ({
        ...stroke,
        dotSize: stroke.dotSize * by,
        minWidth: stroke.minWidth * by,
        maxWidth: stroke.maxWidth * by,
        points: stroke.points.map((point) => ({ ...point, x: point.x * by, y: point.y * by })),
    }));
}

/** What the canvas holds: the strokes of the signer, or their name as text. It follows the canvas as that resizes. */
export class Drawing {
    #pad;
    #sizes = new ResizeObserver(() => this.#fit());
    #width = 0;
    #name = '';

    /**
     * @param {HTMLCanvasElement} canvas
     * @param {() => void} onStroke
     */
    constructor(canvas, onStroke) {
        this.canvas = canvas;
        this.#pad = new SignaturePad(canvas, { penColor: INK, backgroundColor: PAPER });
        this.#pad.addEventListener('beginStroke', () => this.#wipe());
        this.#pad.addEventListener('endStroke', onStroke);
        this.#fit();
        this.#sizes.observe(canvas);
    }

    get isTyped() {
        return this.#name !== '';
    }

    get isEmpty() {
        return !this.isTyped && this.#pad.isEmpty();
    }

    undo() {
        this.#pad.fromData(this.#pad.toData().slice(0, -1));
    }

    clear() {
        this.#name = '';
        this.#pad.clear();
    }

    /** @param {string} name */
    type(name) {
        this.clear();
        this.#name = name.trim();
        if (this.isTyped) this.#write();
    }

    /** @returns {Promise<Blob>} */
    picture() {
        return new Promise((resolve, reject) => {
            this.canvas.toBlob((blob) => (blob ? resolve(blob) : reject(new Error())), 'image/png');
        });
    }

    release() {
        this.#sizes.disconnect();
        this.#pad.off();
    }

    // The canvas keeps its shape, so the strokes scale with its width.
    #fit() {
        const { canvas } = this;
        const { clientWidth: width, clientHeight: height } = canvas;
        if (width === 0 || width === this.#width) return;
        const strokes = scaled(this.#pad.toData(), width / (this.#width || width));
        const ratio = pixelRatio();
        this.#width = width;
        canvas.width = Math.round(width * ratio);
        canvas.height = Math.round(height * ratio);
        canvas.getContext('2d').scale(ratio, ratio);
        this.#pad.fromData(strokes);
        if (this.isTyped) this.#write();
    }

    // A stroke takes the place of the name. The pad's own `clear()` would forget the pointer that the stroke begins with.
    #wipe() {
        if (!this.isTyped) return;
        this.#name = '';
        const { width, height } = this.canvas;
        const context = this.canvas.getContext('2d');
        context.fillStyle = PAPER;
        context.fillRect(0, 0, width, height);
    }

    #write() {
        const { clientWidth: width, clientHeight: height } = this.canvas;
        const context = this.canvas.getContext('2d');
        const size = height / 3;
        const room = width * 0.9;
        context.font = typeface(size);
        const taken = context.measureText(this.#name).width;
        if (taken > room) context.font = typeface((size * room) / taken);
        context.fillStyle = INK;
        context.textAlign = 'center';
        context.textBaseline = 'middle';
        context.fillText(this.#name, width / 2, height / 2);
    }
}
