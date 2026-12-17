import type { FormField } from './components';
import type { SharedContext } from './contract.gen';
import type { FormValues } from './form-values';
import { isSecret } from './remember';

// What a page offers to share with a message, which the composer shows as a chip.
export type ContextOffer = {
    type: SharedContext['type'];
    // The chip's words.
    label: string;
    // What the message carries, read as the user sends it, so that it is the page as it is then.
    read: () => SharedContext | undefined;
};

let offers: readonly ContextOffer[] = [];
const listeners = new Set<() => void>();

const changed = () => listeners.forEach((listener) => listener());

// A page's record, list or screen, its selection and its form each offer themselves while they show, until the function
// that this returns runs. After a visit the chips describe the new page, and what a sent message shared stays its own.
export function offerContext(offer: ContextOffer): () => void {
    offers = [...offers, offer];
    changed();
    return () => {
        offers = offers.filter((each) => each !== offer);
        changed();
    };
}

// The same array until an offer comes or goes.
export function contextOffers(): readonly ContextOffer[] {
    return offers;
}

export function subscribeToContextOffers(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

// The page's own reference goes with a message until the user takes it off. A selection and a form wait until the user
// turns them on, since they share more than where the user is.
export function isSharedByDefault({ type }: Pick<ContextOffer, 'type'>): boolean {
    return type === 'record' || type === 'list' || type === 'screen';
}

// The values of a form that travel with it, since only the browser has them: those of the fields that it shows, but a
// password and a file, which the server drops too.
export function sharedFormValues(fields: FormField[], values: FormValues): FormValues {
    const shared = fields.filter((field) => !isSecret(field));
    return Object.fromEntries(
        shared.flatMap((field) => (Object.hasOwn(values, field.name) ? [[field.name, values[field.name]]] : [])),
    );
}
