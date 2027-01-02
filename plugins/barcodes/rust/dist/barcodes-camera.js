import { l, o, s } from "./icons.js";
import { n, r, t } from "./words.js";
// src/barcodes-camera.js
var a = {
	NotAllowedError: "refused",
	SecurityError: "refused",
	NotFoundError: "missing",
	OverconstrainedError: "missing",
	NotReadableError: "busy",
	AbortError: "busy"
}, i = 100, c = class extends o {
	static properties = {
		labels: { attribute: !1 },
		formats: { attribute: !1 },
		_problem: { state: !0 },
		_hasLight: { state: !0 },
		_isLit: { state: !0 }
	};
	#e;
	#t = 0;
	#n = () => document.hidden && this.#o("barcodes-stop");
	constructor() {
		super(), this.labels = void 0, this.formats = [], this._problem = void 0, this._hasLight = !1, this._isLit = !1;
	}
	createRenderRoot() {
		return this;
	}
	connectedCallback() {
		super.connectedCallback(), document.addEventListener("visibilitychange", this.#n), this.#r();
	}
	disconnectedCallback() {
		super.disconnectedCallback(), document.removeEventListener("visibilitychange", this.#n), this.#c();
	}
	render() {
		if (!this.labels) return s;
		let o = t(this.labels);
		return l`
            <div class="flex flex-col gap-2">
                <video
                    class="max-h-[50dvh] w-full rounded-lg bg-muted"
                    aria-hidden="true"
                    playsinline
                    .muted=${!0}
                    ?hidden=${this._problem !== void 0}
                ></video>
                <p role="status" class="text-sm ${this._problem ? "text-destructive" : "text-muted-foreground"}">
                    ${o(this._problem ?? "hint")}
                </p>
                <div class="flex flex-wrap gap-2">
                    ${this._hasLight && !this._problem ? l`<button
                                  type="button"
                                  class="${n} ${r}"
                                  aria-pressed=${this._isLit ? "true" : "false"}
                                  @click=${this.#a}
                              >
                                  ${o("light")}
                              </button>` : s}
                    <button
                        type="button"
                        class="${n} ${r}"
                        data-stop
                        @click=${() => this.#o("barcodes-stop")}
                    >
                        ${o("stop")}
                    </button>
                </div>
            </div>
        `;
	}
	async #r() {
		let l = ++this.#t;
		try {
			let o = import("./reader.js");
			o.catch(() => {});
			let s = await navigator.mediaDevices.getUserMedia({
				audio: !1,
				video: {
					facingMode: "environment",
					width: { ideal: 1280 }
				}
			});
			if (l !== this.#t) {
				e(s);
				return;
			}
			this.#e = s;
			let { readerOf: n } = await o;
			await this.#i(s, n(this.formats), l);
		} catch (o) {
			l === this.#t && this.#s(a[o?.name] ?? "failed");
		}
	}
	async #i(l, o, s) {
		if (await this.updateComplete, s !== this.#t) return;
		let [n] = l.getVideoTracks();
		n.addEventListener("ended", () => s === this.#t && this.#s("busy")), this._hasLight = n.getCapabilities?.().torch === !0;
		let r = this.querySelector("video");
		for (r.srcObject = l, await r.play(); s === this.#t;) {
			let l = r.videoWidth > 0 ? await o(r) : void 0;
			if (s !== this.#t) return;
			if (l) {
				this.#o("barcodes-read", l);
				return;
			}
			await new Promise((l) => setTimeout(l, i));
		}
	}
	#a() {
		let l = !this._isLit;
		this.#e?.getVideoTracks()[0].applyConstraints({ advanced: [{ torch: l }] }).then(() => {
			this._isLit = l;
		}, () => {
			this._hasLight = !1;
		});
	}
	#o(l, o) {
		this.#c(), this.dispatchEvent(new CustomEvent(l, { detail: o }));
	}
	#s(l) {
		this.#c(), this._problem = l;
	}
	#c() {
		this.#t += 1, e(this.#e), this.#e = void 0;
	}
};
function e(l) {
	for (let o of l?.getTracks() ?? []) o.stop();
}
customElements.define("barcodes-camera", c);
