// The `MapsPicker` layout: a map around the two inputs that hold the place. The inputs are the panel's own, so their
// rules, their errors and what the user may change stay the form's, and a user who can't see the map types the place.
import { PlaceMap, placeOf } from './place-map.js';

let count = 0;

/**
 * @typedef {import('../resources/js/halogen/maps-picker.schema').MapsPickerProps} Props
 * @typedef {import('@halogenhq/core').HalogenLayoutElement<Props>} Layout
 */
class MapsPicker extends HTMLElement {
    #root = this.attachShadow({ mode: 'open' });
    // In the light DOM, beside the inputs that the renderer owns, where Leaflet's stylesheet reaches it.
    #canvas = document.createElement('div');
    #keys = document.createElement('p');
    // Says where the pin went, which only the inputs show.
    #status = document.createElement('p');
    /** @type {Props | undefined} */
    #props;
    #component;
    #form;
    #map;
    #stop;

    constructor() {
        super();
        this.#canvas.className = 'halogen-maps-canvas';
        this.#canvas.setAttribute('role', 'region');
        this.#keys.id = `halogen-maps-keys-${++count}`;
        this.#keys.hidden = true;
        this.#status.className = 'sr-only';
        this.#status.setAttribute('role', 'status');
        const group = this.#root.appendChild(document.createElement('div'));
        group.setAttribute('role', 'group');
        group.setAttribute('aria-labelledby', 'label');
        group.part = 'group';
        group.innerHTML = '<div id="label" part="label"></div><slot></slot><div part="inputs"></div>';
    }

    set props(props) {
        const hasChanged = JSON.stringify(props) !== JSON.stringify(this.#props);
        this.#props = props;
        if (hasChanged) this.#draw();
    }

    set component(component) {
        const couldPick = this.#canPick();
        this.#component = component;
        if (this.#canPick() !== couldPick) this.#draw();
    }

    set form(form) {
        if (form === this.#form) return;
        this.#form = form;
        this.#draw();
    }

    set slotNames(names) {
        this.#root
            .querySelector('[part=inputs]')
            .replaceChildren(...names.map((name) => Object.assign(document.createElement('slot'), { name })));
    }

    connectedCallback() {
        if (!this.contains(this.#canvas)) this.append(this.#canvas, this.#keys, this.#status);
        this.#draw();
    }

    disconnectedCallback() {
        this.#clear();
    }

    #clear() {
        this.#stop?.();
        this.#map?.remove();
        this.#stop = this.#map = undefined;
        this.#canvas.replaceChildren();
    }

    #input(name) {
        return this.#component?.children.find((child) => child.name === name);
    }

    // The form leaves alone what the user can't change. A map that invites a click then would lie.
    #canPick() {
        const isOpen = (input) => input && !input.disabled && !input.readOnly;
        return (
            !!this.#form &&
            this.#form.operation !== 'view' &&
            !!this.#props &&
            isOpen(this.#input(this.#props.latitude)) &&
            isOpen(this.#input(this.#props.longitude))
        );
    }

    #place() {
        return placeOf(this.#form?.get(this.#props.latitude), this.#form?.get(this.#props.longitude));
    }

    #write(name, degrees) {
        // A decimal column's input holds text.
        this.#form.set(name, this.#input(name).type === 'number' ? degrees : String(degrees));
    }

    #draw() {
        if (!this.isConnected || !this.#props) return;
        this.#clear();
        const { label, latitude, longitude, map } = this.#props;
        const canPick = this.#canPick();
        this.#root.querySelector('[part=label]').textContent = label;
        this.#canvas.setAttribute('aria-label', canPick ? map.labels.pick : map.labels.map);
        this.#keys.textContent = map.labels.keys;
        if (canPick) this.#canvas.setAttribute('aria-describedby', this.#keys.id);
        else this.#canvas.removeAttribute('aria-describedby');
        this.#map = new PlaceMap(
            this.#canvas,
            map,
            this.#place(),
            canPick
                ? ({ lat, lng }) => {
                      this.#write(latitude, lat);
                      this.#write(longitude, lng);
                      this.#status.textContent = `${label}: ${lat}, ${lng}`;
                  }
                : undefined,
        );
        this.#stop = this.#form?.subscribe(() => this.#map.show(this.#place()));
    }
}

customElements.define('maps-picker', MapsPicker);
