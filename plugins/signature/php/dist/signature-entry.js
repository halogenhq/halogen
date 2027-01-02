import { a, i, n, r, s as t } from "./paper.js";
// src/signature-entry.js
var e = class extends i {
	static properties = {
		props: { attribute: !1 },
		value: { attribute: !1 }
	};
	constructor() {
		super(), this.props = void 0, this.value = void 0;
	}
	createRenderRoot() {
		return this;
	}
	render() {
		let { props: i, value: e } = this;
		if (!i) return a;
		let o = r(i.labels);
		return e?.signer ? t`
            <div class="flex flex-col gap-2 text-sm">
                <p class="font-medium" dir="auto">${e.signer}</p>
                ${n({
			signature: e,
			props: i,
			t: o
		})}
            </div>
        ` : t`<span class="text-muted-foreground">${o("none")}</span>`;
	}
};
customElements.define("signature-entry", e);
