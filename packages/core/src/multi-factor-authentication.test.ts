import { afterEach, describe, expect, it, vi } from 'vitest';
import {
    createPasskey,
    getPasskey,
    isConditionalMediationAvailable,
    isPasskeySupported,
    qrCode,
} from './multi-factor-authentication';

afterEach(() => vi.unstubAllGlobals());

class FakeCredential {
    static parseCreationOptionsFromJSON = (options: unknown) => ({ created: options });
    static parseRequestOptionsFromJSON = (options: unknown) => ({ requested: options });
    toJSON = () => ({ id: 'abc' });
}

describe('isPasskeySupported', () => {
    it('asks for a browser that reads the options as JSON', () => {
        expect(isPasskeySupported()).toBe(false);
        vi.stubGlobal('PublicKeyCredential', class {});
        expect(isPasskeySupported()).toBe(false);
        vi.stubGlobal('PublicKeyCredential', FakeCredential);
        expect(isPasskeySupported()).toBe(true);
    });
});

describe('isConditionalMediationAvailable', () => {
    it("asks the browser whether a field's autofill offers passkeys", async () => {
        expect(await isConditionalMediationAvailable()).toBe(false);
        vi.stubGlobal('PublicKeyCredential', FakeCredential);
        expect(await isConditionalMediationAvailable()).toBe(false);
        vi.stubGlobal(
            'PublicKeyCredential',
            class extends FakeCredential {
                static isConditionalMediationAvailable = () => Promise.resolve(true);
            },
        );
        expect(await isConditionalMediationAvailable()).toBe(true);
    });
});

describe('createPasskey and getPasskey', () => {
    it("hand the browser the server's options, and answer the credential's JSON", async () => {
        const credentials = {
            create: vi.fn().mockResolvedValue(new FakeCredential()),
            get: vi.fn().mockResolvedValue(new FakeCredential()),
        };
        vi.stubGlobal('PublicKeyCredential', FakeCredential);
        vi.stubGlobal('navigator', { credentials });
        expect(await createPasskey({ publicKey: { challenge: 'a' } as never })).toBe('{"id":"abc"}');
        expect(await getPasskey({ publicKey: { challenge: 'b' } })).toBe('{"id":"abc"}');
        expect(credentials.create).toHaveBeenCalledWith({ publicKey: { created: { challenge: 'a' } } });
        expect(credentials.get).toHaveBeenCalledWith({ publicKey: { requested: { challenge: 'b' } } });
    });

    it("pass the mediation and the signal of a field's autofill", async () => {
        const get = vi.fn().mockResolvedValue(new FakeCredential());
        vi.stubGlobal('PublicKeyCredential', FakeCredential);
        vi.stubGlobal('navigator', { credentials: { get } });
        const signal = new AbortController().signal;
        await getPasskey({ publicKey: { challenge: 'c' } }, { mediation: 'conditional', signal });
        expect(get).toHaveBeenCalledWith({
            publicKey: { requested: { challenge: 'c' } },
            mediation: 'conditional',
            signal,
        });
    });

    it('answer null when the user cancels', async () => {
        const refuse = vi.fn().mockRejectedValue(new Error('NotAllowedError'));
        vi.stubGlobal('PublicKeyCredential', FakeCredential);
        vi.stubGlobal('navigator', { credentials: { create: refuse, get: refuse } });
        expect(await createPasskey({ publicKey: {} as never })).toBeNull();
        expect(await getPasskey({ publicKey: { challenge: 'b' } })).toBeNull();
    });
});

describe('qrCode', () => {
    it('draws each dark module as one unit square, inside a quiet zone of four modules', () => {
        const { size, path } = qrCode('otpauth://totp/Forge:ann?secret=JBSWY3DPEHPK3PXP');
        // The smallest code is 21 modules wide, and the quiet zone adds 4 on each side.
        expect(size).toBeGreaterThanOrEqual(21 + 8);
        expect(path).toMatch(/^(M\d+ \d+h1v1h-1z)+$/);
        expect(path.startsWith('M4 4h1v1h-1z')).toBe(true);
    });
});
