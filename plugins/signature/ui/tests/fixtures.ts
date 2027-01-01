import { vi } from 'vitest';
import type { SignatureEntryProps } from '../resources/js/halogen/signature-entry.schema';
import type { SignaturePadProps } from '../resources/js/halogen/signature-pad.schema';

// What jsdom lacks and a browser has: the box's size, which `resizeTo()` changes, and its pixels.
const watchers = new Set<() => void>();
let width = 480;
vi.stubGlobal(
    'ResizeObserver',
    class {
        #tell: () => void;
        constructor(callback: () => void) {
            this.#tell = callback;
        }
        observe() {
            watchers.add(this.#tell);
        }
        disconnect() {
            watchers.delete(this.#tell);
        }
    },
);
Object.defineProperties(HTMLCanvasElement.prototype, {
    clientWidth: { configurable: true, get: () => width },
    clientHeight: { configurable: true, get: () => width / 2 },
});
export function resizeTo(next: number) {
    width = next;
    for (const tell of watchers) tell();
}

// The calls that the box's context took, by name.
export const painted: { name: string; args: unknown[] }[] = [];
const contexts = new WeakMap<HTMLCanvasElement, unknown>();
HTMLCanvasElement.prototype.getContext = function (this: HTMLCanvasElement) {
    if (!contexts.has(this)) {
        const state: Record<string, unknown> = {};
        contexts.set(
            this,
            new Proxy(state, {
                get: (_, name: string) => {
                    if (name in state) return state[name];
                    return (...args: unknown[]) => {
                        painted.push({ name, args });
                        // Each letter is half as wide as the face is tall.
                        if (name === 'measureText') {
                            const size = Number(/([\d.]+)px/.exec(String(state.font))?.[1]);
                            return { width: (String(args[0]).length * size) / 2 };
                        }
                        return undefined;
                    };
                },
                set: (_, name: string, value) => {
                    state[name] = value;
                    return true;
                },
            }),
        );
    }
    return contexts.get(this);
} as never;
HTMLCanvasElement.prototype.toBlob = function (callback) {
    callback(new Blob(['picture'], { type: 'image/png' }));
};
URL.createObjectURL = () => 'blob:http://localhost/picture';
URL.revokeObjectURL = () => undefined;

const entryLabels: SignatureEntryProps['labels'] = {
    none: 'Not signed',
    picture: 'Signature of :name',
    signed: 'Signed on :date',
    signedTyped: 'Signed with a typed name on :date',
};

const labels: SignaturePadProps['labels'] = {
    ...entryLabels,
    signer: "Signer's name",
    canvas: 'Sign here',
    undo: 'Undo',
    clear: 'Clear',
    useName: 'Use the name as the signature',
    accept: 'Accept',
    accepted: "Accepted. It's stored with the form.",
    signAgain: 'Sign again',
    remove: 'Clear the signature',
    removed: 'Saving the form clears the signature.',
    keep: 'Keep the signature',
    needName: "Type the signer's name first.",
    needSignature: 'Sign in the box first, or use the name as the signature.',
    nameUsed: 'The name is the signature.',
    undone: 'The last stroke is gone.',
    cleared: 'The box is empty.',
    uploading: 'Uploading the signature',
    failed: "The signature couldn't be uploaded.",
};

const reader = { locale: 'en', timeZone: 'Asia/Ho_Chi_Minh' };

export const padProps: SignaturePadProps = { ...reader, statement: 'I received the parcels in good order.', labels };
export const entryProps: SignatureEntryProps = { ...reader, labels: entryLabels };

export const saved = {
    id: 7,
    signer: 'Nguyễn Thị Ánh',
    method: 'drawn' as const,
    statement: 'I received the parcels in good order.',
    signedAt: '2026-11-11T02:30:00Z',
    url: 'https://files.example.com/signatures/7.png?signature=abc',
    clearable: false,
};
