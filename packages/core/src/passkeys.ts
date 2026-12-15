// Whether the browser takes WebAuthn's options as the server's JSON.
export function isPasskeySupported() {
    return typeof PublicKeyCredential !== 'undefined' && 'parseRequestOptionsFromJSON' in PublicKeyCredential;
}

// The new credential's JSON, or null when the user cancels or the device refuses.
export async function createPasskey(options: { publicKey: PublicKeyCredentialCreationOptionsJSON }) {
    const credential = await navigator.credentials
        .create({ publicKey: PublicKeyCredential.parseCreationOptionsFromJSON(options.publicKey) })
        .catch(() => null);
    return credential instanceof PublicKeyCredential ? JSON.stringify(credential.toJSON()) : null;
}

// The assertion's JSON, or null when the user cancels or the device refuses.
export async function getPasskey(options: { publicKey: PublicKeyCredentialRequestOptionsJSON }) {
    const credential = await navigator.credentials
        .get({ publicKey: PublicKeyCredential.parseRequestOptionsFromJSON(options.publicKey) })
        .catch(() => null);
    return credential instanceof PublicKeyCredential ? JSON.stringify(credential.toJSON()) : null;
}
